//! The look back on a year or a month: works a recap out from the plays the history keeps on
//! this computer, offers one around the new year, and has the picture at its end drawn.

mod card;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use gpui::{App, ClipboardItem, Context, Entity, Image, ImageFormat, Task};
use i18n::t;
use jiff::tz::TimeZone;
use jiff::{Timestamp, civil};
use logic::recap::{Depth, Period, Play, Recap, Song, periods, season};
use music::{CoverSize, Track, TrackId};

use crate::history::plays::PlayLog;
use crate::{
    Addition, AppSettings, Io, Library, Outcome, Playback, Session, Shelf, Toast, Toasts, join,
    mosaic,
};

/// How long the app runs before it looks whether there is a year to look back on, so a launch
/// does not wait on it.
const SETTLE: Duration = Duration::from_secs(4);
/// How often it looks again, for an app left running into December.
const LOOK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// How many covers the offer shows.
const OFFER_COVERS: usize = 5;

/// What is known of the recap on screen.
#[derive(Clone)]
pub enum RecapState {
    Loading,
    Ready(Arc<Recap>),
    Failed,
}

/// The picture a recap ends with.
#[derive(Clone)]
pub enum RecapCard {
    Drawing,
    Ready(Arc<Image>),
    Failed,
}

/// A year worth looking back on, which Home shows around its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecapOffer {
    pub year: i16,
    pub covers: Vec<Arc<str>>,
}

/// The recap on screen, the periods one can be opened for, and the year on offer.
pub struct Recaps {
    session: Entity<Session>,
    library: Entity<Library>,
    playback: Entity<Playback>,
    settings: Entity<AppSettings>,
    io: Io,
    log: PlayLog,
    open: bool,
    /// The years and months the history holds plays of, the newest first.
    periods: Vec<Period>,
    state: RecapState,
    card: RecapCard,
    offer: Option<RecapOffer>,
    loading: Option<Task<()>>,
    drawing: Option<Task<()>>,
    saving: Option<Task<()>>,
    asking: Option<Task<()>>,
    /// Looks now and then whether there is a year to offer.
    _season: Task<()>,
}

impl Recaps {
    pub fn new(
        session: Entity<Session>,
        library: Entity<Library>,
        playback: Entity<Playback>,
        settings: Entity<AppSettings>,
        database: storage::Database,
        io: Io,
        cx: &mut Context<Self>,
    ) -> Self {
        let season = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            while this.update(cx, |this, cx| this.look_for_offer(cx)).is_ok() {
                cx.background_executor().timer(LOOK_EVERY).await;
            }
        });
        Self {
            session,
            library,
            playback,
            settings,
            io,
            log: PlayLog::new(database),
            open: false,
            periods: Vec::new(),
            state: RecapState::Loading,
            card: RecapCard::Drawing,
            offer: None,
            loading: None,
            drawing: None,
            saving: None,
            asking: None,
            _season: season,
        }
    }

    /// Whether a recap is on screen.
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn state(&self) -> &RecapState {
        &self.state
    }

    pub fn card(&self) -> &RecapCard {
        &self.card
    }

    /// The years and months with plays to tell about, the newest first.
    pub fn periods(&self) -> &[Period] {
        &self.periods
    }

    /// The year Home offers to look back on, while there is one that was not put away.
    pub fn offer(&self) -> Option<&RecapOffer> {
        self.offer.as_ref()
    }

    /// Puts the offer away for good. The history page still opens the recap.
    pub fn dismiss_offer(&mut self, cx: &mut Context<Self>) {
        let Some(offer) = self.offer.take() else {
            return;
        };
        self.settings
            .update(cx, |settings, cx| settings.dismiss_recap(offer.year, cx));
        cx.notify();
    }

    /// Puts the recap of `period` on screen, or without one that of the year people look back on
    /// now. The one already on screen stays until the new one is worked out.
    pub fn show(&mut self, period: Option<Period>, cx: &mut Context<Self>) {
        if !self.open || matches!(self.state, RecapState::Failed) {
            self.state = RecapState::Loading;
            self.card = RecapCard::Drawing;
        }
        self.open = true;
        let found = self.work_out(period, cx);
        self.loading = Some(cx.spawn(async move |this, cx| {
            let found = join(found).await;
            this.update(cx, |this, cx| {
                this.loading = None;
                match found {
                    Ok(found) => {
                        let recap = Arc::new(found.recap);
                        this.periods = found.periods;
                        this.state = RecapState::Ready(recap.clone());
                        this.draw(recap, cx);
                    }
                    Err(error) => {
                        log::warn!("recap: cannot work out a recap: {error:#}");
                        this.state = RecapState::Failed;
                    }
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        self.loading = None;
        self.drawing = None;
        self.state = RecapState::Loading;
        self.card = RecapCard::Drawing;
        cx.notify();
    }

    /// The provider's larger copy of a cover of its songs, for one drawn big. `None` when it can
    /// name none or is not signed in now.
    pub fn large_cover(&self, provider: &str, cover: &str, cx: &App) -> Option<String> {
        let session = self.session.read(cx);
        let shelf = match provider == session.local_slug() {
            true => Shelf::Local,
            false if session.provider_slug() == Some(provider) => Shelf::Streaming,
            false => return None,
        };
        session.client_of(shelf)?.cover_at(cover, CoverSize::Large)
    }

    /// How many of the top songs can be played now. A service that is not signed in keeps its
    /// songs.
    pub fn playable(&self, cx: &App) -> usize {
        match &self.state {
            RecapState::Ready(recap) => self.reachable(&recap.songs, cx).len(),
            _ => 0,
        }
    }

    /// Plays the top songs from the most played one on.
    pub fn play(&mut self, cx: &mut Context<Self>) {
        let RecapState::Ready(recap) = &self.state else {
            return;
        };
        let tracks: Vec<Track> = self.reachable(&recap.songs, cx).into_iter().cloned().collect();
        if tracks.is_empty() {
            return;
        }
        self.playback
            .update(cx, |playback, cx| playback.start(tracks, 0, None, cx));
    }

    /// Saves the top songs as a playlist named after the period. A playlist lives on one shelf,
    /// so the one with more of the songs takes it.
    pub fn save_playlist(&mut self, cx: &mut Context<Self>) {
        let RecapState::Ready(recap) = &self.state else {
            return;
        };
        let ids: Vec<TrackId> = self
            .reachable(&recap.songs, cx)
            .into_iter()
            .filter_map(|track| track.id.clone())
            .collect();
        let name = t!("recap-playlist", period = period_name(recap.period));
        keep_as_playlist(&self.library, name.to_string(), ids, cx);
    }

    /// Writes the picture to `path` and says how it went.
    pub fn save_card(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        let RecapCard::Ready(image) = &self.card else {
            return;
        };
        let image = image.clone();
        let target = path.clone();
        let written = self
            .io
            .spawn_blocking(move || std::fs::write(&target, &image.bytes));
        self.saving = Some(cx.spawn(async move |_, cx| {
            let written = match written.await {
                Ok(written) => written.map_err(anyhow::Error::from),
                Err(error) => Err(error.into()),
            };
            cx.update(|cx| match written {
                Ok(()) => {
                    Toasts::post(
                        Toast::new(Outcome::Done, "toast-recap-saved")
                            .action("song-show-in-folder", move |cx| cx.reveal_path(&path)),
                        cx,
                    );
                }
                Err(error) => {
                    log::warn!("recap: cannot write {}: {error:#}", path.display());
                    Toasts::show(Outcome::Failed, "toast-recap-save-failed", cx);
                }
            });
        }));
    }

    /// Puts the picture on the clipboard.
    pub fn copy_card(&self, cx: &mut App) {
        let RecapCard::Ready(image) = &self.card else {
            return;
        };
        cx.write_clipboard(gpui::ClipboardKind::Standard, ClipboardItem::new_image(image));
        Toasts::show(Outcome::Done, "toast-recap-copied", cx);
    }

    /// The file name the picture is offered under.
    pub fn card_name(&self) -> String {
        match &self.state {
            RecapState::Ready(recap) => match recap.period {
                Period::Year(year) => format!("kasana-{year}.png"),
                Period::Month(year, month) => format!("kasana-{year}-{month:02}.png"),
            },
            _ => "kasana.png".to_owned(),
        }
    }

    /// The songs a provider in use now can play.
    fn reachable<'a>(&self, songs: &'a [Song], cx: &App) -> Vec<&'a Track> {
        let slugs = self.session.read(cx).active_slugs();
        songs
            .iter()
            .filter(|song| song.track.playable && slugs.iter().any(|slug| **slug == *song.provider))
            .map(|song| &song.track)
            .collect()
    }

    fn work_out(
        &self,
        period: Option<Period>,
        cx: &App,
    ) -> tokio::task::JoinHandle<Result<Found>> {
        let log = self.log.clone();
        let local = self.library.read(cx).shared_tracks(Shelf::Local);
        self.io
            .spawn_blocking(move || Found::read(&log, period, &local))
    }

    /// Works out the year to offer while the season lasts and it was not put away.
    fn look_for_offer(&mut self, cx: &mut Context<Self>) {
        let year = season(today()).filter(|year| !self.settings.read(cx).recap_dismissed(*year));
        let Some(year) = year else {
            if self.offer.take().is_some() {
                cx.notify();
            }
            return;
        };
        let found = self.work_out(Some(Period::Year(year)), cx);
        self.asking = Some(cx.spawn(async move |this, cx| {
            let found = join(found).await;
            this.update(cx, |this, cx| {
                this.asking = None;
                let offer = match found {
                    Ok(found) => (found.recap.depth() != Depth::Empty).then(|| RecapOffer {
                        year,
                        covers: found.recap.covers(OFFER_COVERS),
                    }),
                    Err(error) => {
                        log::warn!("recap: cannot look for a year to offer: {error:#}");
                        return;
                    }
                };
                if this.offer != offer {
                    this.offer = offer;
                    cx.notify();
                }
            })
            .ok();
        }));
    }

    /// Has the picture of `recap` drawn, unless there is too little to put on one.
    fn draw(&mut self, recap: Arc<Recap>, cx: &mut Context<Self>) {
        self.card = RecapCard::Drawing;
        self.drawing = None;
        if recap.depth() == Depth::Empty {
            return;
        }
        let covers: Vec<String> = card::covers(&recap)
            .into_iter()
            .map(|(provider, cover)| {
                self.large_cover(&provider, &cover, cx)
                    .unwrap_or_else(|| cover.to_string())
            })
            .collect();
        let palette = covers.first().map(|cover| ui::palette(cover.clone(), cx));
        let http = cx.http_client();
        let fonts = card::Fonts::load(cx);
        let io = self.io.clone();
        self.drawing = Some(cx.spawn(async move |this, cx| {
            let palette = match palette {
                Some(palette) => palette.await,
                None => Default::default(),
            };
            let drawn = join(io.spawn(async move {
                let mut pictures = Vec::new();
                for cover in covers {
                    match mosaic::fetch(&http, &cover).await {
                        Ok(bytes) => pictures.push(bytes),
                        Err(error) => log::warn!("recap: cannot load a cover: {error:#}"),
                    }
                }
                tokio::task::spawn_blocking(move || card::draw(&recap, pictures, palette, fonts))
                    .await?
            }))
            .await;
            this.update(cx, |this, cx| {
                this.card = match drawn {
                    Ok(bytes) => {
                        RecapCard::Ready(Arc::new(Image::from_bytes(ImageFormat::PNG, bytes)))
                    }
                    Err(error) => {
                        log::warn!("recap: cannot draw the picture: {error:#}");
                        RecapCard::Failed
                    }
                };
                cx.notify();
            })
            .ok();
        }));
    }
}

/// What a read of the history finds out for one period.
struct Found {
    recap: Recap,
    periods: Vec<Period>,
}

impl Found {
    /// Reads the plays of `period`, or without one those of the year people look back on now or
    /// the newest year with plays in it.
    fn read(log: &PlayLog, period: Option<Period>, local: &[Track]) -> Result<Self> {
        let zone = TimeZone::system();
        let times = log.times()?;
        let since = times.first().copied();
        let periods = periods(times, &zone);
        let today = today();
        let running = season(today)
            .map(Period::Year)
            .filter(|year| periods.contains(year));
        let period = period
            .or(running)
            .or(periods.first().copied())
            .unwrap_or(Period::Year(today.year()));
        let (from, to) = period.span(&zone);
        let mut plays = log.between(from, to)?;
        name_genres(&mut plays, local);
        let earlier = log.artists_before(from)?;
        Ok(Self {
            recap: Recap::of(period, plays, &earlier, since, &zone),
            periods,
        })
    }
}

/// Fills in the genres of plays made before the history kept them, from the local files.
fn name_genres(plays: &mut [Play], local: &[Track]) {
    if plays.iter().all(|play| !play.track.genres.is_empty()) {
        return;
    }
    let known: HashMap<&TrackId, &Vec<String>> = local
        .iter()
        .filter(|track| !track.genres.is_empty())
        .filter_map(|track| Some((track.id.as_ref()?, &track.genres)))
        .collect();
    for play in plays
        .iter_mut()
        .filter(|play| play.track.genres.is_empty())
    {
        let named = play.track.id.as_ref().and_then(|id| known.get(id));
        if let Some(genres) = named {
            play.track.genres = (*genres).clone();
        }
    }
}

/// Saves `ids` as a playlist called `name` on the shelf that holds more of them, or says that
/// there is nothing to save.
pub(crate) fn keep_as_playlist(
    library: &Entity<Library>,
    name: String,
    ids: Vec<TrackId>,
    cx: &mut App,
) {
    let (local, streamed): (Vec<_>, Vec<_>) = ids
        .into_iter()
        .partition(|id| Shelf::of_track(id).local());
    let (ids, shelf) = match local.len() >= streamed.len() {
        true => (local, Shelf::Local),
        false => (streamed, Shelf::Streaming),
    };
    if ids.is_empty() {
        Toasts::show(Outcome::Info, "toast-songs-out-of-reach", cx);
        return;
    }
    library.update(cx, |library, cx| {
        library.create_playlist(name, Addition::Tracks(ids), shelf, cx)
    });
}

/// The name of a period: the year, or the month with its year.
pub fn period_name(period: Period) -> String {
    match period {
        Period::Year(year) => year.to_string(),
        Period::Month(year, month) => {
            let month = month_name(month);
            t!("recap-month", month = &month, year = year.to_string()).to_string()
        }
    }
}

/// The full name of a month, 1 being January, as it stands on its own.
pub fn month_name(month: i8) -> gpui::SharedString {
    i18n::lookup(&format!("month-name-{}", month.clamp(1, 12)), None)
}

fn today() -> civil::Date {
    Timestamp::now()
        .to_zoned_datetime(TimeZone::system())
        .date()
}
