//! Kasana Cloud: an optional account that gives Kasana a name, a picture and a few kilobytes of
//! storage for the settings. It is not a music provider. The session token lives in the same
//! private folder as the providers' sign-ins and is never shown.

use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context as _, Result};
use gpui::{Context, Entity, Task};
use serde::{Deserialize, Serialize};

use crate::{AppSettings, Io, Outcome, Toasts};

/// Where Kasana Cloud lives. The environment variable `KASANA_CLOUD_URL` replaces it for tests.
const DEFAULT_URL: &str = "https://kasana.kasateo.lol";
const URL_VARIABLE: &str = "KASANA_CLOUD_URL";
/// The one file of the account's storage that holds the settings.
const SETTINGS_FILE: &str = "settings.toml";
const SLUG: &str = "kasanacloud";
/// How long a request may take before the cloud counts as unreachable.
const TIMEOUT: Duration = Duration::from_secs(15);
/// How long settings stand still before they are uploaded.
/// How long the app waits for the browser to finish the Discord sign-in.
const WAIT: Duration = Duration::from_secs(120);
const SETTLE: Duration = Duration::from_secs(5);
/// The side of the square avatar the server keeps, and the most bytes it takes.
const AVATAR_SIDE: u32 = 192;
const AVATAR_BYTES: usize = 120 * 1024;

/// The address of Kasana Cloud, with `KASANA_CLOUD_URL` replacing it for tests.
pub fn cloud_base() -> String {
    base()
}

fn base() -> String {
    std::env::var(URL_VARIABLE)
        .ok()
        .map(|url| url.trim().trim_end_matches('/').to_owned())
        .filter(|url| !url.is_empty())
        .unwrap_or_else(|| DEFAULT_URL.to_owned())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudError {
    /// The cloud did not answer.
    Offline,
    /// The name or password was refused, or the session ran out.
    Credentials,
    /// The name is taken.
    Taken,
    /// The server turned down what was sent, such as a name or password it does not accept.
    Invalid,
    /// A file or picture over the size the cloud takes.
    TooLarge,
    Server,
    /// The browser did not come back in time.
    Timeout,
    /// The sign-in the browser finished was refused.
    Auth,
}

impl CloudError {
    /// The Fluent key that says what went wrong.
    pub fn key(self) -> &'static str {
        match self {
            Self::Offline => "cloud-error-offline",
            Self::Credentials => "cloud-error-credentials",
            Self::Taken => "cloud-error-server",
            Self::Invalid => "cloud-error-server",
            Self::TooLarge => "cloud-error-too-large",
            Self::Server => "cloud-error-server",
            Self::Timeout => "cloud-error-timeout",
            Self::Auth => "cloud-error-auth",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CloudUsage {
    pub bytes: u64,
    pub limit: u64,
    pub files: u64,
}

/// A program the account is signed in to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudProgram {
    Kasana,
    Tonika,
}

impl CloudProgram {
    /// Reads the server's name for a program. One this version does not know is left out.
    fn read(id: &str) -> Option<Self> {
        match id {
            "kasana" => Some(Self::Kasana),
            "tonika" => Some(Self::Tonika),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Kasana => "Kasana",
            Self::Tonika => "Tonika",
        }
    }
}

/// The programs in the server's answer about the account, the one used last first.
fn programs(me: &Json) -> Vec<CloudProgram> {
    me.get("programs")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
        .filter_map(|program| CloudProgram::read(program.get("id")?.as_str()?))
        .collect()
}

#[derive(Clone, Serialize, Deserialize)]
struct Auth {
    username: String,
    token: String,
}

#[derive(Deserialize)]
struct Granted {
    token: String,
    user: Json,
}

type Json = serde_json::Value;

/// What a refresh learned about the account.
struct Overview {
    usage: Option<CloudUsage>,
    programs: Vec<CloudProgram>,
    avatar: Option<PathBuf>,
    /// The settings file the cloud holds, with when it last changed in seconds since 1970.
    remote: Option<(String, Option<i64>)>,
}

pub struct Cloud {
    settings: Entity<AppSettings>,
    io: Io,
    http: reqwest::Client,
    account: Option<Auth>,
    usage: Option<CloudUsage>,
    programs: Vec<CloudProgram>,
    avatar: Option<PathBuf>,
    busy: bool,
    waiting: bool,
    wait: Option<Task<()>>,
    error: Option<CloudError>,
    /// Whether the cloud holds settings newer than these, waiting for the user to take them.
    newer: bool,
    uploaded: Option<String>,
    task: Option<Task<()>>,
    settle: Option<Task<()>>,
}

impl Cloud {
    pub fn new(settings: Entity<AppSettings>, io: Io, cx: &mut Context<Self>) -> Self {
        cx.observe(&settings, |this, _, cx| this.changed(cx)).detach();
        let mut cloud = Self {
            settings,
            io,
            http: music::tls::client(),
            account: None,
            usage: None,
            programs: Vec::new(),
            avatar: None,
            busy: false,
            waiting: false,
            wait: None,
            error: None,
            newer: false,
            uploaded: None,
            task: None,
            settle: None,
        };
        if let Some(auth) = read_auth() {
            cloud.avatar = cached_avatar();
            cloud.account = Some(auth);
            cloud.refresh(true, cx);
        }
        cloud
    }

    pub fn username(&self) -> Option<&str> {
        self.account.as_ref().map(|auth| auth.username.as_str())
    }

    pub fn signed_in(&self) -> bool {
        self.account.is_some()
    }

    pub fn usage(&self) -> Option<CloudUsage> {
        self.usage
    }

    /// The programs this account is signed in to, the one used last first.
    pub fn programs(&self) -> &[CloudProgram] {
        &self.programs
    }

    /// The cached avatar as a `file://` address, for the picture to show.
    pub fn avatar(&self) -> Option<String> {
        self.avatar
            .as_ref()
            .map(|path| format!("file://{}", path.display()))
    }

    pub fn busy(&self) -> bool {
        self.busy
    }

    pub fn error(&self) -> Option<CloudError> {
        self.error
    }

    pub fn newer(&self) -> bool {
        self.newer
    }

    /// Whether the browser has been opened and the app waits for it to come back.
    pub fn waiting(&self) -> bool {
        self.waiting
    }

    /// Opens the browser on the website's Discord sign-in. The site finishes the sign-in and
    /// sends the browser to `kasana://auth?code=`, which reaches [`Self::finish`].
    pub fn begin_discord(&mut self, cx: &mut Context<Self>) {
        if self.busy || self.waiting {
            return;
        }
        let url = format!("{}/api/auth/discord?target=app", base());
        if let Err(error) = open::that_detached(&url) {
            log::warn!("cloud: cannot open the browser: {error}");
            return self.fail(CloudError::Server, cx);
        }
        self.error = None;
        self.waiting = true;
        self.wait = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(WAIT).await;
            this.update(cx, |this, cx| {
                if this.waiting {
                    this.waiting = false;
                    this.error = Some(CloudError::Timeout);
                    cx.notify();
                }
            })
            .ok();
        }));
        cx.notify();
    }

    pub fn cancel(&mut self, cx: &mut Context<Self>) {
        self.waiting = false;
        self.wait = None;
        self.error = None;
        cx.notify();
    }

    /// Trades the code the browser brought back for a session.
    pub fn finish(&mut self, code: String, cx: &mut Context<Self>) {
        if !self.waiting {
            return;
        }
        self.waiting = false;
        self.wait = None;
        self.begin(cx);
        let http = self.http.clone();
        let io = self.io.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let done = io
                .spawn(async move {
                    let response = http
                        .post(format!("{}/api/auth/exchange", base()))
                        .timeout(TIMEOUT)
                        .json(&serde_json::json!({ "code": code }))
                        .send()
                        .await
                        .map_err(|_| CloudError::Offline)?;
                    let response = check(response)?;
                    let granted: Granted =
                        response.json().await.map_err(|_| CloudError::Server)?;
                    let auth = Auth {
                        username: granted
                            .user
                            .get("username")
                            .and_then(Json::as_str)
                            .unwrap_or_default()
                            .to_owned(),
                        token: granted.token,
                    };
                    write_auth(&auth);
                    Ok::<_, CloudError>(auth)
                })
                .await
                .unwrap_or(Err(CloudError::Server));
            this.update(cx, |this, cx| match done {
                Ok(auth) => {
                    this.busy = false;
                    this.account = Some(auth);
                    this.error = None;
                    this.refresh(false, cx);
                }
                Err(CloudError::Credentials) => this.fail(CloudError::Auth, cx),
                Err(error) => this.fail(error, cx),
            })
            .ok();
        }));
    }

    pub fn sign_out(&mut self, cx: &mut Context<Self>) {
        music::credentials::remove(&auth_path());
        forget_avatar();
        self.account = None;
        self.usage = None;
        self.programs.clear();
        self.avatar = None;
        self.newer = false;
        self.uploaded = None;
        self.error = None;
        self.busy = false;
        self.waiting = false;
        self.wait = None;
        self.task = None;
        self.settle = None;
        cx.notify();
    }

    /// Reads the account again: its usage, its avatar and whether its settings are newer. A quiet
    /// refresh, which the app does at start, says nothing when the cloud cannot be reached.
    pub fn refresh(&mut self, quiet: bool, cx: &mut Context<Self>) {
        let Some(auth) = self.account.clone() else {
            return;
        };
        self.begin(cx);
        let http = self.http.clone();
        let io = self.io.clone();
        let local = self.settings.read(cx).export_text();
        self.task = Some(cx.spawn(async move |this, cx| {
            let done = io
                .spawn(async move { overview(&http, &auth).await })
                .await
                .unwrap_or(Err(CloudError::Server));
            this.update(cx, |this, cx| {
                this.busy = false;
                match done {
                    Ok(overview) => {
                        this.error = None;
                        this.usage = overview.usage;
                        this.programs = overview.programs;
                        if overview.avatar.is_some() || this.avatar.is_none() {
                            this.avatar = overview.avatar;
                        }
                        let auto = this.settings.read(cx).cloud_auto_sync();
                        match overview.remote {
                            Some((text, modified)) => {
                                if text.trim() == local.trim() {
                                    this.uploaded = Some(local);
                                } else if auto && modified.unwrap_or(i64::MAX) > last_synced() {
                                    this.newer = true;
                                    Toasts::show(Outcome::Info, "toast-cloud-newer", cx);
                                }
                            }
                            None => {}
                        }
                    }
                    Err(CloudError::Credentials) => {
                        if !quiet {
                            this.error = Some(CloudError::Credentials);
                        }
                        music::credentials::remove(&auth_path());
                        this.account = None;
                    }
                    Err(error) => this.error = (!quiet).then_some(error),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    /// Sends the settings to the cloud now.
    pub fn upload_settings(&mut self, cx: &mut Context<Self>) {
        self.send_settings(true, cx);
    }

    /// Sends the settings; only a press of the button (`manual`) says so when it is done.
    fn send_settings(&mut self, manual: bool, cx: &mut Context<Self>) {
        let Some(auth) = self.account.clone() else {
            return;
        };
        if self.busy {
            return;
        }
        self.begin(cx);
        let text = self.settings.read(cx).export_text();
        let http = self.http.clone();
        let io = self.io.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let sent = text.clone();
            let done = io
                .spawn(async move {
                    let response = http
                        .put(format!("{}/api/files/{SETTINGS_FILE}", base()))
                        .bearer_auth(&auth.token)
                        .header("content-type", "application/toml")
                        .timeout(TIMEOUT)
                        .body(text)
                        .send()
                        .await
                        .map_err(|_| CloudError::Offline)?;
                    check(response).map(|_| ())
                })
                .await
                .unwrap_or(Err(CloudError::Server));
            this.update(cx, |this, cx| {
                this.busy = false;
                match done {
                    Ok(()) => {
                        this.uploaded = Some(sent);
                        this.newer = false;
                        this.error = None;
                        remember_sync();
                        if manual {
                            Toasts::show(Outcome::Done, "toast-cloud-uploaded", cx);
                        }
                        this.refresh(true, cx);
                    }
                    Err(error) => this.fail(error, cx),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    /// Replaces the settings with the ones the cloud holds.
    pub fn download_settings(&mut self, cx: &mut Context<Self>) {
        let Some(auth) = self.account.clone() else {
            return;
        };
        if self.busy {
            return;
        }
        self.begin(cx);
        let http = self.http.clone();
        let io = self.io.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let done = io
                .spawn(async move { fetch_settings(&http, &auth).await })
                .await
                .unwrap_or(Err(CloudError::Server));
            this.update(cx, |this, cx| {
                this.busy = false;
                match done {
                    Ok(Some((text, _))) => {
                        let applied = this
                            .settings
                            .update(cx, |settings, cx| settings.import_text(&text, cx));
                        match applied {
                            Ok(()) => {
                                this.uploaded = Some(text);
                                this.newer = false;
                                this.error = None;
                                remember_sync();
                                Toasts::show(Outcome::Done, "toast-cloud-downloaded", cx);
                            }
                            Err(_) => this.fail(CloudError::Invalid, cx),
                        }
                    }
                    Ok(None) => Toasts::show(Outcome::Info, "toast-cloud-nothing", cx),
                    Err(error) => this.fail(error, cx),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    /// Sets the avatar from the picture at `path`, which is cut to a square and shrunk first.
    pub fn set_avatar(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let Some(auth) = self.account.clone() else {
            return;
        };
        if self.busy {
            return;
        }
        self.begin(cx);
        let http = self.http.clone();
        let io = self.io.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let done = io
                .spawn(async move {
                    let bytes = tokio::task::spawn_blocking(move || prepare_avatar(&path))
                        .await
                        .map_err(|_| CloudError::Server)?
                        .map_err(|_| CloudError::Invalid)?;
                    let response = http
                        .put(format!("{}/api/me/avatar", base()))
                        .bearer_auth(&auth.token)
                        .header("content-type", "image/jpeg")
                        .timeout(TIMEOUT)
                        .body(bytes.clone())
                        .send()
                        .await
                        .map_err(|_| CloudError::Offline)?;
                    check(response)?;
                    Ok::<_, CloudError>(store_avatar(&bytes))
                })
                .await
                .unwrap_or(Err(CloudError::Server));
            this.update(cx, |this, cx| {
                this.busy = false;
                match done {
                    Ok(avatar) => {
                        this.avatar = avatar;
                        this.error = None;
                    }
                    Err(error) => this.fail(error, cx),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    pub fn remove_avatar(&mut self, cx: &mut Context<Self>) {
        let Some(auth) = self.account.clone() else {
            return;
        };
        if self.busy {
            return;
        }
        self.begin(cx);
        let http = self.http.clone();
        let io = self.io.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let done = io
                .spawn(async move {
                    let response = http
                        .delete(format!("{}/api/me/avatar", base()))
                        .bearer_auth(&auth.token)
                        .timeout(TIMEOUT)
                        .send()
                        .await
                        .map_err(|_| CloudError::Offline)?;
                    check(response).map(|_| ())
                })
                .await
                .unwrap_or(Err(CloudError::Server));
            this.update(cx, |this, cx| {
                this.busy = false;
                match done {
                    Ok(()) => {
                        forget_avatar();
                        this.avatar = None;
                        this.error = None;
                    }
                    Err(error) => this.fail(error, cx),
                }
                cx.notify();
            })
            .ok();
        }));
    }

    fn begin(&mut self, cx: &mut Context<Self>) {
        self.busy = true;
        self.error = None;
        cx.notify();
    }

    fn fail(&mut self, error: CloudError, cx: &mut Context<Self>) {
        self.busy = false;
        self.error = Some(error);
        if error == CloudError::Credentials && self.account.is_some() {
            music::credentials::remove(&auth_path());
            self.account = None;
        }
        cx.notify();
    }

    /// Settings changed: with automatic sync on, uploads them once they have stood still.
    fn changed(&mut self, cx: &mut Context<Self>) {
        if self.account.is_none() || self.newer || !self.settings.read(cx).cloud_auto_sync() {
            return;
        }
        self.settle = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            this.update(cx, |this, cx| {
                let text = this.settings.read(cx).export_text();
                if this.uploaded.as_deref() != Some(text.as_str()) && !this.busy && !this.newer {
                    this.send_settings(false, cx);
                }
            })
            .ok();
        }));
    }
}

fn check(response: reqwest::Response) -> Result<reqwest::Response, CloudError> {
    let status = response.status();
    match status.as_u16() {
        _ if status.is_success() => Ok(response),
        401 | 403 => Err(CloudError::Credentials),
        409 => Err(CloudError::Taken),
        413 => Err(CloudError::TooLarge),
        400 | 422 => Err(CloudError::Invalid),
        _ => Err(CloudError::Server),
    }
}

async fn overview(http: &reqwest::Client, auth: &Auth) -> Result<Overview, CloudError> {
    let response = http
        .get(format!("{}/api/me", base()))
        .bearer_auth(&auth.token)
        .timeout(TIMEOUT)
        .send()
        .await
        .map_err(|_| CloudError::Offline)?;
    let me: Json = check(response)?
        .json()
        .await
        .map_err(|_| CloudError::Server)?;
    let usage = me.get("usage").map(|usage| CloudUsage {
        bytes: usage.get("bytes").and_then(Json::as_u64).unwrap_or(0),
        limit: usage.get("limit").and_then(Json::as_u64).unwrap_or(0),
        files: usage.get("files").and_then(Json::as_u64).unwrap_or(0),
    });
    let has_avatar = me
        .get("user")
        .and_then(|user| user.get("avatar"))
        .and_then(Json::as_bool)
        .unwrap_or(false);
    let mut avatar = None;
    if has_avatar
        && let Ok(response) = http
            .get(format!("{}/api/me/avatar", base()))
            .bearer_auth(&auth.token)
            .timeout(TIMEOUT)
            .send()
            .await
        && let Ok(response) = check(response)
        && let Ok(bytes) = response.bytes().await
    {
        avatar = store_avatar(&bytes);
    }
    let remote = fetch_settings(http, auth).await.ok().flatten();
    Ok(Overview {
        usage,
        programs: programs(&me),
        avatar,
        remote,
    })
}

/// The settings file the cloud holds and when it changed, or `None` when it holds none.
async fn fetch_settings(
    http: &reqwest::Client,
    auth: &Auth,
) -> Result<Option<(String, Option<i64>)>, CloudError> {
    let response = http
        .get(format!("{}/api/files/{SETTINGS_FILE}", base()))
        .bearer_auth(&auth.token)
        .timeout(TIMEOUT)
        .send()
        .await
        .map_err(|_| CloudError::Offline)?;
    if response.status().as_u16() == 404 {
        return Ok(None);
    }
    let response = check(response)?;
    let modified = response
        .headers()
        .get("last-modified")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| jiff::fmt::rfc2822::parse(value).ok())
        .map(|stamp| stamp.timestamp().as_second());
    let text = response.text().await.map_err(|_| CloudError::Server)?;
    Ok(Some((text, modified)))
}

fn private_dir() -> PathBuf {
    music::credentials::dir(SLUG)
}

fn auth_path() -> PathBuf {
    private_dir().join(music::credentials::FILE)
}

fn read_auth() -> Option<Auth> {
    let auth: Auth = serde_json::from_slice(&fs::read(auth_path()).ok()?).ok()?;
    (!auth.token.is_empty()).then_some(auth)
}

fn write_auth(auth: &Auth) {
    let result = serde_json::to_vec(auth)
        .map_err(anyhow::Error::from)
        .and_then(|bytes| music::credentials::write(&auth_path(), &bytes));
    if let Err(error) = result {
        log::warn!("cloud: cannot keep the session: {error:#}");
    }
}

fn cache_dir() -> PathBuf {
    music::credentials::root()
}

fn avatar_prefix() -> &'static str {
    "cloud-avatar-"
}

/// Keeps the avatar's bytes in the cache under a name that changes with them, so a new picture
/// is never taken for the old one.
fn store_avatar(bytes: &[u8]) -> Option<PathBuf> {
    use std::hash::{Hash as _, Hasher as _};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    bytes.hash(&mut hasher);
    let dir = cache_dir();
    fs::create_dir_all(&dir).ok()?;
    forget_avatar();
    let path = dir.join(format!("{}{:016x}.jpg", avatar_prefix(), hasher.finish()));
    fs::write(&path, bytes).ok()?;
    Some(path)
}

fn cached_avatar() -> Option<PathBuf> {
    fs::read_dir(cache_dir())
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(avatar_prefix()))
        })
}

fn forget_avatar() {
    let Ok(entries) = fs::read_dir(cache_dir()) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(avatar_prefix()))
        {
            fs::remove_file(path).ok();
        }
    }
}

fn sync_stamp() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("kasana")
        .join("cloud-sync")
}

/// When settings last went to or came from the cloud, in seconds since 1970.
fn last_synced() -> i64 {
    fs::read_to_string(sync_stamp())
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

fn remember_sync() {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let path = sync_stamp();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).ok();
    }
    fs::write(path, now.to_string()).ok();
}

/// Reads the picture at `path`, cuts it to a square, shrinks it and encodes it as a JPEG small
/// enough for the cloud.
fn prepare_avatar(path: &Path) -> Result<Vec<u8>> {
    let image = image::ImageReader::open(path)
        .context("cannot open the picture")?
        .with_guessed_format()
        .context("cannot read the picture")?
        .decode()
        .context("cannot decode the picture")?;
    let square = image
        .resize_to_fill(AVATAR_SIDE, AVATAR_SIDE, image::imageops::FilterType::Lanczos3)
        .to_rgb8();
    for quality in [88, 75, 60, 45, 30] {
        let mut bytes = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, quality)
            .encode_image(&square)
            .context("cannot encode the picture")?;
        if bytes.len() <= AVATAR_BYTES {
            return Ok(bytes);
        }
    }
    anyhow::bail!("the picture does not fit")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_programs_and_an_older_server_are_no_trouble() {
        let me = serde_json::json!({ "programs": [{ "id": "tonika", "last": 2 }, { "id": "later" }, {}, { "id": "kasana" }] });
        assert_eq!(programs(&me), [CloudProgram::Tonika, CloudProgram::Kasana]);
        assert!(programs(&serde_json::json!({ "user": {} })).is_empty());
    }
}
