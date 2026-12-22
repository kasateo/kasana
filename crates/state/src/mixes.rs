//! The mixes made from the listening history on this computer, kept up as songs are played. Any
//! of them plays at once or is saved as a playlist, and a refresh picks other songs.

use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Context, Entity, Subscription, Task};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use logic::mixes::{Kind, Pick, mixes};
use music::{Track, TrackId};

use crate::history::plays::PlayLog;
use crate::recap::keep_as_playlist;
use crate::{History, Io, Library, Playback, Session, SessionEvent, Shelf, join};

/// How long the history and the library rest before the mixes are made again.
const SETTLE: Duration = Duration::from_secs(5);
/// How far back the mixes look, in days.
const REACH: i64 = 3 * 365;
const DAY: i64 = 24 * 60 * 60 * 1000;

/// One mix with songs that can be played now.
#[derive(Clone)]
pub struct Mix {
    pub kind: Kind,
    pub tracks: Rc<Vec<Track>>,
}

impl Mix {
    /// The covers of its first songs, each once.
    pub fn covers(&self, limit: usize) -> Vec<&str> {
        let mut covers: Vec<&str> = Vec::with_capacity(limit);
        for cover in self
            .tracks
            .iter()
            .filter_map(|track| track.cover.as_deref())
        {
            if covers.len() == limit {
                break;
            }
            if !covers.contains(&cover) {
                covers.push(cover);
            }
        }
        covers
    }
}

pub struct Mixes {
    session: Entity<Session>,
    library: Entity<Library>,
    playback: Entity<Playback>,
    io: Io,
    log: PlayLog,
    mixes: Vec<Mix>,
    /// Added to the day, so the mixes change daily and on every refresh.
    turn: u64,
    /// How many plays the history showed when the mixes were made last.
    seen: Option<usize>,
    /// Whether the library came in, whose unheard songs the deep cuts draw on.
    stocked: bool,
    making: Option<Task<()>>,
    _heard: [Subscription; 3],
}

impl Mixes {
    pub fn new(
        session: Entity<Session>,
        library: Entity<Library>,
        playback: Entity<Playback>,
        history: Entity<History>,
        database: storage::Database,
        io: Io,
        cx: &mut Context<Self>,
    ) -> Self {
        let heard = [
            cx.observe(&history, |this, history, cx| {
                let plays = history.read(cx).tracks().len();
                if this.seen != Some(plays) {
                    this.seen = Some(plays);
                    this.make(SETTLE, cx);
                }
            }),
            cx.subscribe(&session, |this, _, event, cx| {
                if let SessionEvent::SignedOut | SessionEvent::SignedIn = event {
                    this.make(SETTLE, cx);
                }
            }),
            cx.observe(&library, |this, library, cx| {
                // the library changes often, and only its first coming in is worth new mixes
                let held = library.read(cx);
                let empty = |shelf| held.shared_tracks(shelf).is_empty();
                let ready = !empty(Shelf::Local) || !empty(Shelf::Streaming);
                if ready && !this.stocked {
                    this.stocked = true;
                    this.make(SETTLE, cx);
                }
            }),
        ];
        let mut mixes = Self {
            session,
            library,
            playback,
            io,
            log: PlayLog::new(database),
            mixes: Vec::new(),
            turn: 0,
            seen: None,
            stocked: false,
            making: None,
            _heard: heard,
        };
        mixes.make(SETTLE, cx);
        mixes
    }

    /// The mixes with enough songs, always in the same order.
    pub fn all(&self) -> &[Mix] {
        &self.mixes
    }

    pub fn get(&self, kind: Kind) -> Option<&Mix> {
        self.mixes.iter().find(|mix| mix.kind == kind)
    }

    /// Picks other songs.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        self.make(Duration::ZERO, cx);
    }

    /// Plays the mix from the song at `place` on.
    pub fn play(&self, kind: Kind, place: usize, cx: &mut App) {
        let Some(mix) = self.get(kind) else {
            return;
        };
        let tracks = mix.tracks.to_vec();
        self.playback
            .update(cx, |playback, cx| playback.start(tracks, place, None, cx));
    }

    /// Saves the mix as a playlist called `name`.
    pub fn save(&self, kind: Kind, name: String, cx: &mut App) {
        let Some(mix) = self.get(kind) else {
            return;
        };
        let ids: Vec<TrackId> = mix
            .tracks
            .iter()
            .filter_map(|track| track.id.clone())
            .collect();
        keep_as_playlist(&self.library, name, ids, cx);
    }

    /// Makes the mixes after `rest`, starting over when it is asked again before that.
    fn make(&mut self, rest: Duration, cx: &mut Context<Self>) {
        self.making = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(rest).await;
            let Ok(made) = this.update(cx, |this, cx| this.work_out(cx)) else {
                return;
            };
            let made = join(made).await;
            this.update(cx, |this, cx| {
                this.making = None;
                match made {
                    Ok(found) => {
                        this.mixes = found
                            .into_iter()
                            .map(|mix| Mix {
                                kind: mix.kind,
                                tracks: Rc::new(
                                    mix.songs.into_iter().map(|pick| pick.track).collect(),
                                ),
                            })
                            .collect();
                        cx.notify();
                    }
                    Err(error) => log::warn!("mixes: cannot read the history: {error:#}"),
                }
            })
            .ok();
        }));
    }

    fn work_out(
        &self,
        cx: &App,
    ) -> tokio::task::JoinHandle<anyhow::Result<Vec<logic::mixes::Mix>>> {
        let log = self.log.clone();
        let (slugs, streaming, local) = {
            let session = self.session.read(cx);
            (
                session.active_slugs(),
                session.provider_slug().map(str::to_owned),
                session.local_slug().to_owned(),
            )
        };
        let library = self.library.read(cx);
        let shelves = [
            (Some(local), library.shared_tracks(Shelf::Local)),
            (streaming, library.shared_tracks(Shelf::Streaming)),
        ];
        let turn = self.turn;
        self.io.spawn_blocking(move || {
            let now = Timestamp::now().as_millisecond();
            let mut plays = log.between(now - REACH * DAY, i64::MAX)?;
            plays.retain(|play| {
                play.track.playable && slugs.iter().any(|slug| **slug == *play.provider)
            });
            let stock: Vec<Pick> = shelves
                .into_iter()
                .filter_map(|(slug, tracks)| Some((std::sync::Arc::<str>::from(slug?), tracks)))
                .flat_map(|(provider, tracks)| {
                    let songs = tracks
                        .iter()
                        .filter(|track| track.playable && track.id.is_some());
                    songs
                        .map(|track| Pick {
                            track: track.clone(),
                            provider: provider.clone(),
                        })
                        .collect::<Vec<_>>()
                })
                .collect();
            let seed = (now / DAY)
                .unsigned_abs()
                .wrapping_add(turn.wrapping_mul(7919));
            Ok(mixes(&plays, &stock, now, seed, &TimeZone::system()))
        })
    }
}
