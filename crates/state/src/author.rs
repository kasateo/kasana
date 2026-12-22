use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash as _, Hasher as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context as _, Result, bail};
use gpui::{Context, SharedString, Task};

use crate::updates::AGENT;
use crate::{Io, Network};

/// The page of Kasana's author, which About opens.
pub const SITE: &str = "https://kasateo.lol";
/// Where the author's Discord picture is served from, the one his own site shows.
const AVATAR: &str = "https://kasateo.lol/avatar.jpg";
/// The picture the build ships with, shown until one has been fetched and whenever none can be.
const SHIPPED: &[u8] = include_bytes!("../../../assets/kasateo/avatar.jpg");
const TIMEOUT: Duration = Duration::from_secs(20);
/// The least a picture can be and still be one, so an error page is never kept.
const LEAST_BYTES: usize = 2_000;
const PREFIX: &str = "author-avatar-";
const EXTENSION: &str = "jpg";

/// The picture of Kasana's author. The newest one fetched is kept on disk, named by its content,
/// so it outlives the network and a new one is never shown from the cache of the old. The first
/// launch, and any launch where none was ever fetched, shows the one the build ships with.
pub struct Author {
    dir: PathBuf,
    picture: PathBuf,
    load: Option<Task<()>>,
}

impl Default for Author {
    fn default() -> Self {
        let dir = dirs::data_local_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("kasana");
        let picture = newest(&dir).unwrap_or_else(|| shipped(&dir));
        Self {
            dir,
            picture,
            load: None,
        }
    }
}

impl Author {
    /// The picture to draw, as a `file://` address.
    pub fn avatar(&self) -> SharedString {
        format!("file://{}", self.picture.display()).into()
    }

    /// Looks for a newer picture, once per launch and only while the network is there.
    pub fn want(&mut self, cx: &mut Context<Self>) {
        if self.load.is_some() || Network::lost(cx) {
            return;
        }
        let dir = self.dir.clone();
        let http = music::tls::client();
        self.load = Some(Io::global(cx).load(
            async move { fetch(&http, &dir).await },
            |this: &mut Self, loaded, cx| match loaded {
                Ok(path) if path != this.picture => {
                    this.picture = path;
                    cx.notify();
                }
                Ok(_) => {}
                Err(error) => log::warn!("author: cannot refresh the picture: {error:#}"),
            },
            cx,
        ));
    }
}

/// The newest picture saved by an earlier fetch.
fn newest(dir: &Path) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(PREFIX))
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .max()
        .map(|(_, path)| path)
}

/// Writes the shipped picture next to the fetched ones, so the image cache can read it by path.
fn shipped(dir: &Path) -> PathBuf {
    let path = named(dir, SHIPPED);
    if !path.exists() {
        let written = fs::create_dir_all(dir).and_then(|()| fs::write(&path, SHIPPED));
        if let Err(error) = written {
            log::warn!("author: cannot save the shipped picture: {error}");
        }
    }
    path
}

fn named(dir: &Path, bytes: &[u8]) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    dir.join(format!("{PREFIX}{:016x}.{EXTENSION}", hasher.finish()))
}

/// Fetches the picture and saves it as the newest, dropping the ones it replaces.
async fn fetch(http: &reqwest::Client, dir: &Path) -> Result<PathBuf> {
    let bytes = http
        .get(AVATAR)
        .header("User-Agent", AGENT)
        .timeout(TIMEOUT)
        .send()
        .await
        .context("cannot reach the site")?
        .error_for_status()
        .context("the site refused the picture")?
        .bytes()
        .await
        .context("cannot read the picture")?;
    let image = bytes.starts_with(&[0xff, 0xd8]) || bytes.starts_with(b"\x89PNG");
    if bytes.len() < LEAST_BYTES || !image {
        bail!("the site did not send a picture");
    }
    let path = named(dir, &bytes);
    if !path.exists() {
        fs::create_dir_all(dir).context("cannot create the data folder")?;
        let partial = path.with_extension("part");
        fs::write(&partial, &bytes).context("cannot save the picture")?;
        fs::rename(&partial, &path).context("cannot keep the picture")?;
    }
    // the fetched one is the newest now, so the older ones go
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.filter_map(Result::ok) {
            let other = entry.path();
            let name = entry.file_name();
            if other != path && name.to_string_lossy().starts_with(PREFIX) {
                let _ = fs::remove_file(other);
            }
        }
    }
    Ok(path)
}
