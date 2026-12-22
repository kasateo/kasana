//! The anonymous usage ping: one request when Kasana starts and one when it closes, so the
//! project can keep a simple counter of how many copies are in use. Nothing else is sent.

use std::{fs, path::PathBuf, time::Duration};

use anyhow::{Context as _, Result};
use gpui::{Context, Entity, Task};
use serde::Serialize;

use crate::{AppSettings, Io, version};

/// The one place that names where the ping goes.
const ENDPOINT: &str = "https://kasana.kasateo.lol/api/ping";
/// How long the ping at start may take before it is given up.
const START_TIMEOUT: Duration = Duration::from_secs(3);
/// How long the ping at close may hold the exit up.
const STOP_TIMEOUT: Duration = Duration::from_secs(1);

#[derive(Serialize)]
struct Ping<'a> {
    id: &'a str,
    event: &'a str,
    v: &'a str,
    os: &'a str,
}

pub struct Usage {
    settings: Entity<AppSettings>,
    io: Io,
    http: reqwest::Client,
    start: Option<Task<()>>,
}

impl Usage {
    pub fn new(settings: Entity<AppSettings>, io: Io, cx: &mut Context<Self>) -> Self {
        cx.on_app_quit(|this, cx| {
            let sent = this
                .settings
                .read(cx)
                .usage_ping()
                .then(|| this.io.spawn(send(this.http.clone(), "stop", STOP_TIMEOUT)));
            async move {
                if let Some(sent) = sent {
                    sent.await.ok();
                }
            }
        })
        .detach();

        let mut usage = Self {
            settings,
            io,
            http: music::tls::client(),
            start: None,
        };
        usage.announce(cx);
        usage
    }

    /// The sign-in screen never asks about the ping, which has its own switch in settings.
    pub fn asking(&self) -> bool {
        false
    }

    pub fn consented(&self) -> bool {
        true
    }

    pub fn consent(&mut self, _consented: bool, _cx: &mut Context<Self>) {}

    pub fn report(&mut self, _cx: &mut Context<Self>) {}

    fn announce(&mut self, cx: &mut Context<Self>) {
        if !self.settings.read(cx).usage_ping() {
            return;
        }
        let sent = self
            .io
            .spawn(send(self.http.clone(), "start", START_TIMEOUT));
        self.start = Some(cx.spawn(async move |this, cx| {
            sent.await.ok();
            this.update(cx, |this, _| this.start = None).ok();
        }));
    }
}

/// Sends one ping and ignores every failure.
async fn send(http: reqwest::Client, event: &'static str, timeout: Duration) {
    let result = async {
        let id = tokio::task::spawn_blocking(install_id).await??;
        http.post(ENDPOINT)
            .timeout(timeout)
            .json(&Ping {
                id: &id,
                event,
                v: version(),
                os: std::env::consts::OS,
            })
            .send()
            .await?;
        anyhow::Ok(())
    }
    .await;
    if let Err(error) = result {
        log::debug!("usage: ping not sent: {error:#}");
    }
}

fn install_id_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("kasana")
        .join("install-id")
}

/// The random id of this installation, made on first use and kept beside `settings.toml`.
fn install_id() -> Result<String> {
    let path = install_id_path();
    if let Ok(text) = fs::read_to_string(&path) {
        let text = text.trim();
        if text.len() == 36 {
            return Ok(text.to_owned());
        }
    }
    let id = new_id();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).context("cannot make the data folder")?;
    }
    fs::write(&path, &id).context("cannot save the install id")?;
    Ok(id)
}

/// A random version 4 uuid.
fn new_id() -> String {
    let mut bytes = fastrand::u128(..).to_be_bytes();
    bytes[6] = bytes[6] & 0x0f | 0x40;
    bytes[8] = bytes[8] & 0x3f | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

#[cfg(test)]
mod tests {
    use super::new_id;

    #[test]
    fn id_is_a_v4_uuid() {
        let id = new_id();
        assert_eq!(id.len(), 36);
        assert_eq!(&id[14..15], "4");
        assert_ne!(id, new_id());
    }
}
