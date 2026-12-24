//! What plays, shown in a stream. It keeps the page OBS opens as a browser source told about the
//! song, its cover, its lyrics and the time while the page is on, and writes the song to a text
//! file for studios that read one.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use broadcast::{Font, Line, Look, Server, Song, Visual, Word};
use gpui::{App, Context, Entity, Subscription, Task};
use i18n::t;
use music::{CoverSize, Listening, LyricsLine, Track, TrackId};

use crate::playback::PlaybackEvent;
use crate::settings::StreamSettings;
use crate::{
    AppSettings, Io, Lyrics, LyricsState, Playback, PlaybackState, Session, Shelf, join, mosaic,
};

/// The fonts the page is set in, by the name its styles use and their place in the app's assets.
const FONTS: [(&str, &str); 3] = [
    ("Inter-Medium.ttf", "fonts/Inter-Medium.ttf"),
    ("Inter-SemiBold.ttf", "fonts/Inter-SemiBold.ttf"),
    ("Inter-Bold.ttf", "fonts/Inter-Bold.ttf"),
];
/// How often the time is checked against what the page was told last.
const CHECK: Duration = Duration::from_secs(2);
/// How far the page's time may be off before it is told again.
const DRIFT: Duration = Duration::from_millis(120);
/// How often the page hears how loud the bands are while it draws them, and how often it is looked
/// at whether it does.
const BEAT: Duration = Duration::from_millis(33);
const LULL: Duration = Duration::from_millis(500);
const FILE: &str = "now-playing.txt";

/// How the page is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamState {
    Off,
    Starting,
    On,
    /// Another program holds the port.
    Busy,
}

/// What the song on show is told apart by.
#[derive(Clone, PartialEq)]
struct Shown {
    id: Option<TrackId>,
    song: Song,
    cover: Option<Arc<str>>,
}

impl Shown {
    fn of(track: &Track, live: bool) -> Self {
        Self {
            id: track.id.clone(),
            song: Song {
                title: track.name.clone(),
                artist: track.artists.to_string(),
                length: match live {
                    true => 0,
                    false => millis(track.duration),
                },
            },
            cover: track.cover.clone(),
        }
    }
}

/// The time the page was last told, and when.
#[derive(Clone, Copy)]
struct Told {
    playing: bool,
    position: Duration,
    at: Instant,
}

impl Told {
    /// Whether a page told this shows something else than what is so now.
    fn off(&self, playing: bool, position: Duration) -> bool {
        let shows = match self.playing {
            true => self.position + self.at.elapsed(),
            false => self.position,
        };
        self.playing != playing || shows.abs_diff(position) > DRIFT
    }
}

pub struct StreamPage {
    playback: Entity<Playback>,
    lyrics: Entity<Lyrics>,
    session: Entity<Session>,
    settings: Entity<AppSettings>,
    io: Io,
    state: StreamState,
    server: Option<Server>,
    /// The choices the page and the file follow now.
    follows: StreamSettings,
    dressed: Option<Look>,
    /// The song told last, `None` inside for nothing playing.
    shown: Option<Option<Shown>>,
    /// The revision of the lyrics told last.
    lines: Option<u64>,
    told: Option<Told>,
    /// The text written to the file last.
    written: Option<String>,
    pages: usize,
    starting: Option<Task<()>>,
    painting: Option<Task<()>>,
    writing: Option<Task<()>>,
    /// What keeps the page told, held only while there is something to tell.
    following: Option<([Subscription; 3], Task<()>)>,
    /// Hands the page the sound's levels, held only while the visualizer is on it.
    sounding: Option<Task<()>>,
    /// Keeps the analyser at work, which rests while nobody listens.
    listening: Option<Listening>,
}

impl StreamPage {
    pub fn new(
        playback: Entity<Playback>,
        lyrics: Entity<Lyrics>,
        session: Entity<Session>,
        settings: Entity<AppSettings>,
        io: Io,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&settings, |this, _, cx| this.apply(cx)).detach();
        let mut page = Self {
            playback,
            lyrics,
            session,
            settings,
            io,
            state: StreamState::Off,
            server: None,
            follows: StreamSettings::default(),
            dressed: None,
            shown: None,
            lines: None,
            told: None,
            written: None,
            pages: 0,
            starting: None,
            painting: None,
            writing: None,
            following: None,
            sounding: None,
            listening: None,
        };
        page.apply(cx);
        page
    }

    pub fn state(&self) -> StreamState {
        self.state
    }

    /// How many sources show the page now.
    pub fn pages(&self) -> usize {
        self.pages
    }

    /// The address to give OBS.
    pub fn address(&self, cx: &App) -> String {
        format!("http://127.0.0.1:{}/", self.settings.read(cx).stream().port)
    }

    /// The address that shows the page on a ground of its own, for a look at it in a browser.
    pub fn preview(&self, cx: &App) -> String {
        format!("{}?preview", self.address(cx))
    }

    /// Where the song is written for studios that read a file.
    pub fn file() -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("kasana")
            .join(FILE)
    }

    /// Moves the page to the next port no program holds and starts it there.
    pub fn move_port(&mut self, cx: &mut Context<Self>) {
        let taken = self.follows.port;
        let free = self
            .io
            .spawn(async move { broadcast::free_port(taken).await });
        self.starting = Some(cx.spawn(async move |this, cx| {
            let Ok(Some(port)) = free.await else {
                return;
            };
            this.update(cx, |this, cx| {
                this.settings.update(cx, |settings, cx| {
                    settings.change_stream(|stream| stream.port = port, cx)
                });
            })
            .ok();
        }));
    }

    /// Follows the choices the listener made.
    fn apply(&mut self, cx: &mut Context<Self>) {
        let wanted = self.settings.read(cx).stream().clone();
        let started = self.state != StreamState::Off;
        if wanted == self.follows && started == wanted.page {
            // the language may have changed, which the page speaks too
            self.dress(cx);
            return;
        }
        let moved = wanted.port != self.follows.port;
        self.follows = wanted;
        if !self.follows.page || moved {
            self.stop();
        }
        if self.follows.page && self.server.is_none() && self.state != StreamState::Starting {
            self.start(cx);
        }
        self.watch(cx);
        self.sound(cx);
        self.dress(cx);
        self.tell(cx);
        cx.notify();
    }

    fn stop(&mut self) {
        self.server = None;
        self.starting = None;
        self.painting = None;
        self.state = StreamState::Off;
        self.pages = 0;
        self.forget();
    }

    /// Has everything told again, to a server that has heard nothing yet.
    fn forget(&mut self) {
        self.dressed = None;
        self.shown = None;
        self.lines = None;
        self.told = None;
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        self.state = StreamState::Starting;
        let assets = cx.asset_source().clone();
        let fonts = FONTS
            .iter()
            .filter_map(|(name, path)| {
                let bytes = assets.load(path).ok().flatten()?;
                Some(Font { name, bytes })
            })
            .collect();
        let port = self.follows.port;
        let server = self
            .io
            .spawn(async move { Server::start(port, fonts).await });
        self.starting = Some(cx.spawn(async move |this, cx| {
            let server = join(server).await;
            this.update(cx, |this, cx| {
                this.starting = None;
                match server {
                    Ok(server) => {
                        this.server = Some(server);
                        this.state = StreamState::On;
                        this.forget();
                        this.dress(cx);
                        this.tell(cx);
                    }
                    Err(error) => {
                        log::warn!("stream: cannot serve the page: {error:#}");
                        this.state = StreamState::Busy;
                    }
                }
                cx.notify();
            })
            .ok();
        }));
    }

    /// Listens to the player only while a page or the file is on.
    fn watch(&mut self, cx: &mut Context<Self>) {
        if !self.follows.page && !self.follows.file {
            self.following = None;
            return;
        }
        if self.following.is_some() {
            return;
        }
        let heard = [
            cx.observe(&self.playback, |this, _, cx| this.tell(cx)),
            cx.observe(&self.lyrics, |this, _, cx| this.sing(cx)),
            cx.subscribe(&self.playback, |this, _, event, cx| {
                if let PlaybackEvent::Seeked = event {
                    this.time(cx);
                }
            }),
        ];
        let checking = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(CHECK).await;
                let checked = this.update(cx, |this, cx| {
                    this.time(cx);
                    let pages = this.server.as_ref().map_or(0, Server::pages);
                    if this.pages != pages {
                        this.pages = pages;
                        cx.notify();
                    }
                });
                if checked.is_err() {
                    break;
                }
            }
        });
        self.following = Some((heard, checking));
    }

    /// Hands the page the levels of the sound while it draws a visualizer.
    fn sound(&mut self, cx: &mut Context<Self>) {
        if !self.follows.page || !self.follows.visualizer {
            self.sounding = None;
            self.listening = None;
            return;
        }
        if self.sounding.is_some() {
            return;
        }
        self.sounding = Some(cx.spawn(async move |this, cx| {
            loop {
                let heard = this.update(cx, |this, cx| {
                    this.listening = this.hear(cx);
                    this.listening.is_some()
                });
                let rest = match heard {
                    Ok(true) => BEAT,
                    Ok(false) => LULL,
                    Err(_) => break,
                };
                cx.background_executor().timer(rest).await;
            }
        }));
    }

    /// Tells the page's levels once and answers what keeps the analyser at work, `None` while no
    /// page shows a visualizer or nothing is heard on this computer.
    fn hear(&self, cx: &App) -> Option<Listening> {
        let server = self.server.as_ref().filter(|server| server.pages() > 0)?;
        self.dressed.as_ref()?.visual.as_ref()?;
        let Some(spectrum) = self.playback.read(cx).spectrum(cx) else {
            server.levels([&[], &[]]);
            return None;
        };
        let listening = spectrum.listen();
        server.levels([&spectrum.left(), &spectrum.right()]);
        Some(listening)
    }

    /// Tells the page how to look, when that changed.
    fn dress(&mut self, cx: &App) {
        let Some(server) = &self.server else {
            return;
        };
        let chosen = &self.follows;
        let look = Look {
            style: chosen.style,
            panel: chosen.panel,
            align: chosen.align,
            vertical: chosen.vertical,
            accent: chosen.accent,
            cover: chosen.art,
            font: chosen.font,
            radius: chosen.radius.min(40),
            opacity: chosen.opacity.min(100),
            text: chosen.text.clamp(70, 130),
            mirror: chosen.mirror,
            artist: chosen.artist,
            progress: chosen.progress,
            times: chosen.times,
            border: chosen.border,
            motion: chosen.motion,
            lyrics: chosen.lyrics,
            pop: self
                .playback
                .read(cx)
                .lyrics_pop(cx)
                .map(|pop| broadcast::Pop {
                    length: pop.secs() * 1000.,
                    smooth: pop.smooth(),
                    keys: pop.keys(),
                }),
            visual: self.visual(cx),
            hides: chosen.hides,
            language: i18n::language().id().to_owned(),
            idle: t!("stream-idle").to_string(),
        };
        if self.dressed.as_ref() != Some(&look) {
            server.look(&look);
            self.dressed = Some(look);
        }
    }

    /// The visualizer of the song on show with the listener's knobs on it, for a page that has one.
    fn visual(&self, cx: &App) -> Option<Visual> {
        let style = self.playback.read(cx).visualizer_style(cx);
        if !self.follows.visualizer || !style.shown() {
            return None;
        }
        let tuning = self.settings.read(cx).visualizer_tuning(style);
        let knobs = style.knobs().iter();
        Some(Visual {
            style: style.id(),
            knobs: knobs
                .map(|knob| (knob.id(), tuning.percent(*knob)))
                .collect::<BTreeMap<_, _>>(),
        })
    }

    /// Tells the page and the file about the song when another one is shown, then the time.
    fn tell(&mut self, cx: &mut Context<Self>) {
        let shown = {
            let playback = self.playback.read(cx);
            let live = playback.shown_listen_mode(cx).live();
            let track = playback.shown_track(cx);
            track.map(|track| Shown::of(&track, live))
        };
        if self.server.is_some() && self.shown.as_ref() != Some(&shown) {
            let same = |held: &Option<Shown>| match (held, &shown) {
                (Some(held), Some(shown)) => held.song == shown.song && held.id == shown.id,
                _ => false,
            };
            // a cover found late belongs to the song already on show
            if !self.shown.as_ref().is_some_and(same) {
                if let Some(server) = &self.server {
                    server.song(shown.as_ref().map(|shown| &shown.song));
                }
                self.lines = None;
                self.told = None;
                // the song may have a lyrics style of its own
                self.dress(cx);
            }
            self.shown = Some(shown.clone());
            self.paint(shown.as_ref(), cx);
        }
        self.sing(cx);
        self.time(cx);
        self.write(shown.as_ref(), cx);
    }

    /// Fetches the cover of the song on show and hands it to the page.
    fn paint(&mut self, shown: Option<&Shown>, cx: &mut Context<Self>) {
        self.painting = None;
        let Some((shown, cover)) = shown.and_then(|shown| Some((shown, shown.cover.clone()?)))
        else {
            return;
        };
        let shelf = shown.id.as_ref().map(Shelf::of_track);
        let client = shelf.and_then(|shelf| self.session.read(cx).client_of(shelf));
        let large = client.and_then(|client| client.cover_at(&cover, CoverSize::Large));
        let http = cx.http_client();
        let fetched = self.io.spawn(async move {
            if let Some(large) = large
                && let Ok(bytes) = mosaic::fetch(&http, &large).await
            {
                return Ok(bytes);
            }
            mosaic::fetch(&http, &cover).await
        });
        self.painting = Some(cx.spawn(async move |this, cx| {
            let bytes = join(fetched).await;
            this.update(cx, |this, _| match (bytes, &this.server) {
                (Ok(bytes), Some(server)) => server.cover(bytes),
                (Err(error), _) => log::warn!("stream: cannot get the cover: {error:#}"),
                _ => {}
            })
            .ok();
        }));
    }

    /// Hands the page the lyrics once they are those of the song on show.
    fn sing(&mut self, cx: &mut Context<Self>) {
        let (Some(server), Some(Some(shown))) = (&self.server, &self.shown) else {
            return;
        };
        let lyrics = self.lyrics.read(cx);
        let ready =
            *lyrics.state() == LyricsState::Ready && lyrics.following() == shown.id.as_ref();
        let revision = lyrics.revision();
        if !ready || self.lines == Some(revision) {
            return;
        }
        let lines = match lyrics.current().map(|hit| &hit.lyrics) {
            Some(music::Lyrics::Synced { lines }) => lines.iter().map(line).collect(),
            _ => Vec::new(),
        };
        server.lines(&lines);
        self.lines = Some(revision);
    }

    /// Tells the page the time when what it shows is off.
    fn time(&mut self, cx: &mut Context<Self>) {
        let Some(server) = &self.server else {
            return;
        };
        let (playing, position) = playing(self.playback.read(cx), cx);
        if self.told.is_some_and(|told| !told.off(playing, position)) {
            return;
        }
        server.clock(playing, position);
        self.told = Some(Told {
            playing,
            position,
            at: Instant::now(),
        });
    }

    /// Writes the song to the file, or empties it while nothing plays.
    fn write(&mut self, shown: Option<&Shown>, cx: &mut Context<Self>) {
        if !self.follows.file {
            self.written = None;
            return;
        }
        let playing = playing(self.playback.read(cx), cx).0;
        let text = match shown.filter(|_| playing || !self.follows.hides) {
            Some(Shown { song, .. }) if song.artist.is_empty() => song.title.clone(),
            Some(Shown { song, .. }) => format!("{} - {}", song.artist, song.title),
            None => String::new(),
        };
        if self.written.as_ref() == Some(&text) {
            return;
        }
        self.written = Some(text.clone());
        let path = Self::file();
        // one write at a time, so a quick skip never leaves the song before it in the file
        let before = self.writing.take();
        let io = self.io.clone();
        self.writing = Some(cx.spawn(async move |_, _| {
            if let Some(before) = before {
                before.await;
            }
            let written = io.spawn_blocking(move || {
                if let Some(folder) = path.parent() {
                    std::fs::create_dir_all(folder)?;
                }
                std::fs::write(&path, text)
            });
            match written.await {
                Ok(Ok(())) => {}
                Ok(Err(error)) => log::warn!("stream: cannot write {FILE}: {error}"),
                Err(error) => log::warn!("stream: cannot write {FILE}: {error}"),
            }
        }));
    }
}

/// Whether the song on show moves, and where it is, on this computer or a steered device.
fn playing(playback: &Playback, cx: &App) -> (bool, Duration) {
    match playback.steered(cx) {
        Some(steered) => (steered.state.playing, steered.state.live_position()),
        None => (
            *playback.state() == PlaybackState::Playing,
            playback.live_position(),
        ),
    }
}

fn line(line: &LyricsLine) -> Line {
    Line {
        start: millis(line.start),
        end: line.end.map(millis),
        text: line.text.clone(),
        words: line
            .words
            .iter()
            .flatten()
            .map(|word| Word {
                start: millis(word.start),
                end: millis(word.end),
                text: word.text.clone(),
            })
            .collect(),
    }
}

fn millis(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_is_told_again_only_when_the_page_shows_another() {
        let told = Told {
            playing: true,
            position: Duration::from_secs(10),
            at: Instant::now() - Duration::from_secs(5),
        };
        assert!(!told.off(true, Duration::from_secs(15)));
        assert!(told.off(true, Duration::from_secs(16)));
        assert!(told.off(true, Duration::from_secs(10)));
        assert!(told.off(false, Duration::from_secs(15)));

        let paused = Told {
            playing: false,
            ..told
        };
        assert!(!paused.off(false, Duration::from_secs(10)));
    }
}
