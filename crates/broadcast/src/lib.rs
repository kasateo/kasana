//! The page that shows what plays in a stream: a small web server on this computer which OBS and
//! other studio programs open as a browser source. It answers this computer alone, hands out one
//! page with its cover and fonts, and tells every open page about changes the moment they happen.

mod serve;
mod wire;

use std::borrow::Cow;
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context as _, Result};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;

pub use wire::{Accent, Align, Art, Face, Line, Look, Panel, Pop, Song, Style, Vertical, Visual, Word};

/// Where the page is served unless the listener picked another port.
pub const PORT: u16 = 47_811;
/// How many ports after a taken one are tried for a free one.
const TRIED: u16 = 40;

/// One font the page is set in: its file name in the page's styles and its bytes.
pub struct Font {
    pub name: &'static str,
    pub bytes: Cow<'static, [u8]>,
}

/// A value the pages show with a number that grows whenever it changes, so a page is sent only
/// what it has not seen.
#[derive(Clone, Default)]
struct Part<T> {
    version: u64,
    value: T,
}

impl<T> Part<T> {
    fn set(&mut self, value: T) {
        self.version += 1;
        self.value = value;
    }
}

/// Where the song is and whether it moves.
#[derive(Clone, Copy)]
struct Clock {
    playing: bool,
    position: Duration,
    since: Instant,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            playing: false,
            position: Duration::ZERO,
            since: Instant::now(),
        }
    }
}

impl Clock {
    /// Where the song is by now.
    fn now(&self) -> Duration {
        match self.playing {
            true => self.position + self.since.elapsed(),
            false => self.position,
        }
    }
}

/// A cover with the type it is served as.
#[derive(Clone)]
struct Cover {
    kind: &'static str,
    bytes: Arc<[u8]>,
}

/// Everything the pages show, the texts already written the way they are sent.
#[derive(Clone, Default)]
struct Feed {
    look: Part<Arc<str>>,
    song: Part<Arc<str>>,
    lines: Part<Arc<str>>,
    clock: Part<Clock>,
    cover: Part<Option<Cover>>,
    levels: Part<Arc<str>>,
}

/// The running server. Dropping it closes every page's connection and frees the port.
pub struct Server {
    port: u16,
    feed: watch::Sender<Feed>,
    task: JoinHandle<()>,
}

impl Server {
    /// Starts serving on `port` of this computer. It has to run inside a tokio runtime.
    pub async fn start(port: u16, fonts: Vec<Font>) -> Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))
            .await
            .with_context(|| format!("cannot listen on port {port}"))?;
        let port = listener
            .local_addr()
            .context("cannot read the port in use")?
            .port();
        let (feed, pages) = watch::channel(Feed::default());
        let task = tokio::spawn(serve::run(listener, port, pages, fonts.into()));
        Ok(Self { port, feed, task })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// How the page looks.
    pub fn look(&self, look: &Look) {
        let look = wire::written(look);
        self.feed.send_modify(|feed| feed.look.set(look));
    }

    /// The song on show, `None` for nothing. Its cover and its lyrics follow on their own.
    pub fn song(&self, song: Option<&Song>) {
        let song = wire::written(&song);
        self.feed.send_modify(|feed| {
            feed.song.set(song);
            feed.lines.set(wire::written(&None::<()>));
            feed.cover.set(None);
        });
    }

    /// The lyrics of the song on show, none for a song without timed ones.
    pub fn lines(&self, lines: &[Line]) {
        let lines = wire::written(&lines);
        self.feed.send_modify(|feed| feed.lines.set(lines));
    }

    /// The cover of the song on show. Bytes that are no picture a browser draws are left out.
    pub fn cover(&self, bytes: Vec<u8>) {
        let cover = picture(&bytes).map(|kind| Cover {
            kind,
            bytes: bytes.into(),
        });
        self.feed.send_modify(|feed| feed.cover.set(cover));
    }

    /// Where the song is now and whether it moves.
    pub fn clock(&self, playing: bool, position: Duration) {
        let clock = Clock {
            playing,
            position,
            since: Instant::now(),
        };
        self.feed.send_modify(|feed| feed.clock.set(clock));
    }

    /// How loud every band of the left and the right channel is, each from 0 to 1. Told many times
    /// a second, so the levels go out in whole percent.
    pub fn levels(&self, sides: [&[f32]; 2]) {
        let whole = |level: &f32| (level.clamp(0., 1.) * 100.).round() as u8;
        let sides = sides.map(|bands| bands.iter().map(whole).collect::<Vec<_>>());
        let levels = wire::written(&sides);
        self.feed.send_if_modified(|feed| {
            let changed = feed.levels.value != levels;
            if changed {
                feed.levels.set(levels);
            }
            changed
        });
    }

    /// How many pages are open.
    pub fn pages(&self) -> usize {
        // the server holds one receiver itself
        self.feed.receiver_count().saturating_sub(1)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// The first free port after `taken`, for a listener whose port another program holds.
pub async fn free_port(taken: u16) -> Option<u16> {
    for port in (1..=TRIED).filter_map(|step| taken.checked_add(step)) {
        if TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await.is_ok() {
            return Some(port);
        }
    }
    None
}

/// The type of a picture by its first bytes, for the kinds covers come in.
fn picture(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some("image/webp"),
        _ => None,
    }
}
