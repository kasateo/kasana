//! The slides of a recap: which ones its numbers fill, what each of them says, and where the
//! covers stand on it.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{AnyElement, App, Hsla, SharedString, Window, div, px};
use i18n::t;
use jiff::civil::Date;
use logic::recap::{Artist, Depth, Period, Recap, Song};
use music::Track;
use state::period_name;
use ui::{Artwork, contrast, cover_palette, runtime, tabular};

use super::charts;
use super::flights::{Key, Place, Spot};
use super::sheet::{Frame, Sheet};
use crate::shared::format::{count, percent};

/// How many covers the wall of the first slide is made of.
const WALL: usize = 48;
/// How fast the rows of the wall drift, in pixels a second, and the gap between its covers.
const DRIFT: f32 = 16.;
const WALL_GAP: f32 = 8.;
/// How many places the rankings show.
const PLACES: usize = 5;
/// The sides of the albums on a wide sheet, the first place first.
const ALBUM_SIDES: [f32; PLACES] = [320., 250., 200., 160., 130.];
/// The gap between two of them.
const ALBUM_GAP: f32 = 23.;
/// How high the columns under the top songs stand: the shortest, and the longest over that.
const COLUMN: (f32, f32) = (46., 142.);

/// One page of the story.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slide {
    /// The name of the period over a wall of its covers.
    Intro,
    /// The time listened, and how it spread over the period.
    Time,
    Artist,
    Songs,
    Albums,
    Genres,
    /// The hours of the day.
    Hours,
    /// Every day of the period, the longest streak and the busiest one.
    Days,
    /// The first song and the one played on repeat.
    Moments,
    /// The artists heard for the first time.
    New,
    /// The picture to keep.
    Card,
}

impl Slide {
    /// The slides `recap` has something to put on, in the order they are told.
    fn of(recap: &Recap) -> Vec<Self> {
        let full = recap.depth() == Depth::Full;
        let new = recap.discoveries.as_ref().map_or(0, |new| new.count);
        [
            (Self::Intro, true),
            (Self::Time, true),
            (Self::Artist, full && !recap.artists.is_empty()),
            (Self::Songs, recap.songs.len() >= 3),
            (Self::Albums, full && recap.albums.len() >= 3),
            (Self::Genres, full && recap.genres.len() >= 2),
            (Self::Hours, full && recap.favourite_hour().is_some()),
            (Self::Days, full && recap.days.len() >= 7),
            (
                Self::Moments,
                full && (recap.first.is_some() || recap.repeated.is_some()),
            ),
            (Self::New, full && new >= 3),
            (Self::Card, true),
        ]
        .into_iter()
        .filter_map(|(slide, told)| told.then_some(slide))
        .collect()
    }

    /// How long the slide stays before the next one comes, in seconds.
    pub fn seconds(self) -> f32 {
        match self {
            Self::Intro => 5.,
            Self::Genres => 7.,
            Self::Songs | Self::Days | Self::Time => 9.,
            _ => 8.,
        }
    }
}

/// A recap split into slides, with the covers it shows large.
pub(super) struct Story {
    pub recap: Arc<Recap>,
    pub slides: Vec<Slide>,
    wall: Vec<Arc<str>>,
    /// The larger copies of covers the slides draw big.
    large: HashMap<Arc<str>, SharedString>,
    /// The picture of the leading artist, once the provider sent one.
    pub portrait: Option<SharedString>,
}

impl Story {
    /// `large` names the bigger copy of a cover of the provider it is given.
    pub fn new(recap: Arc<Recap>, large: impl Fn(&str, &str) -> Option<String>) -> Self {
        let mut big: HashMap<Arc<str>, SharedString> = HashMap::new();
        let mut want = |provider: &str, cover: Option<&Arc<str>>| {
            if let Some(cover) = cover
                && let Some(url) = large(provider, cover)
            {
                big.insert(cover.clone(), url.into());
            }
        };
        for artist in recap.artists.iter().take(1) {
            want(&artist.provider, artist.cover.as_ref());
        }
        for album in recap.albums.iter().take(PLACES) {
            want(&album.provider, album.cover.as_ref());
        }
        for song in recap.songs.iter().take(PLACES) {
            want(&song.provider, song.track.cover.as_ref());
        }
        Self {
            slides: Slide::of(&recap),
            wall: recap.covers(WALL),
            recap,
            large: big,
            portrait: None,
        }
    }

    pub fn large(&self, cover: &str) -> Option<SharedString> {
        self.large.get(cover).cloned()
    }

    /// The cover whose colour the slide wears.
    pub fn lead(&self, slide: Slide) -> Option<&Arc<str>> {
        let recap = &self.recap;
        let artist = || recap.artists.first()?.cover.as_ref();
        let song = |index: usize| recap.songs.get(index)?.track.cover.as_ref();
        match slide {
            Slide::Artist => artist(),
            Slide::Albums => recap.albums.first()?.cover.as_ref(),
            Slide::Days => busiest_song(recap)
                .and_then(|track| track.cover.as_ref())
                .or_else(|| song(1)),
            Slide::Moments => recap
                .repeated
                .as_ref()
                .and_then(|repeated| repeated.track.cover.as_ref())
                .or_else(|| song(0)),
            Slide::New => recap.discoveries.as_ref()?.artists.first()?.cover.as_ref(),
            Slide::Genres => song(2).or_else(|| song(0)),
            Slide::Hours => song(3).or_else(|| song(0)),
            Slide::Intro | Slide::Time | Slide::Songs | Slide::Card => song(0),
        }
        .or_else(|| self.wall.first())
    }

    /// Where the covers stand on `slide`. The wall drifts, so its places follow `time`.
    pub fn spots(&self, slide: Slide, sheet: Sheet, time: f32) -> Vec<Spot> {
        let recap = &self.recap;
        let mut spots = Spots {
            sheet,
            all: Vec::new(),
        };
        let margin = sheet.margin();
        match slide {
            Slide::Intro => return self.wall_spots(sheet, time),
            Slide::Time => charts::month_spots(recap, sheet, |cover, x, y, side, delay| {
                spots.put(cover, x, y, side, delay)
            }),
            Slide::Artist => {
                let (y, side) = sheet.pick((132., 460.), (84., 300.));
                let lead = recap
                    .artists
                    .first()
                    .and_then(|artist| artist.cover.as_ref());
                spots.put(lead, margin, y, side, 0.);
                for (index, artist) in recap.artists.iter().take(PLACES).enumerate().skip(1) {
                    let (x, y) = runner(sheet, index);
                    spots.put(artist.cover.as_ref(), x, y, 44., 0.1 + index as f32 * 0.05);
                }
            }
            Slide::Songs => {
                for (index, song) in recap.songs.iter().take(PLACES).enumerate() {
                    let delay = index as f32 * 0.06;
                    let cover = song.track.cover.as_ref();
                    match sheet.tall {
                        true => spots.put(cover, margin, song_row(index), 96., delay),
                        false => {
                            let (x, top) = (column(index), COLUMN_FOOT - rise(recap, song));
                            spots.put(cover, x, top - COLUMN_WIDTH, COLUMN_WIDTH, delay);
                        }
                    }
                }
            }
            Slide::Albums => {
                for (index, album) in recap.albums.iter().take(PLACES).enumerate() {
                    let (x, y, side) = album_place(sheet, index);
                    spots.put(album.cover.as_ref(), x, y, side, index as f32 * 0.07);
                }
            }
            Slide::Genres | Slide::Hours | Slide::Card => {}
            Slide::Days => {
                if let Some(track) = busiest_song(recap) {
                    let (x, y, side) = charts::busiest_place(sheet, recap);
                    spots.put(track.cover.as_ref(), x, y, side, 0.5);
                }
            }
            Slide::Moments => {
                for (index, moment) in moments(recap).iter().enumerate() {
                    let (x, y, side) = moment_place(sheet, index);
                    spots.put(moment.track.cover.as_ref(), x, y, side, index as f32 * 0.1);
                }
            }
            Slide::New => {
                for (index, artist) in new_artists(recap, sheet).iter().enumerate() {
                    let (x, y, side) = new_place(sheet, index);
                    spots.put(
                        artist.cover.as_ref(),
                        x,
                        y,
                        side,
                        0.15 + index as f32 * 0.05,
                    );
                }
            }
        }
        spots.all
    }

    /// The wall: rows of covers over the whole stage, drifting against each other.
    fn wall_spots(&self, sheet: Sheet, time: f32) -> Vec<Spot> {
        if self.wall.is_empty() {
            return Vec::new();
        }
        let rows = sheet.pick(4, 5);
        let tile = (sheet.height / rows as f32).max(sheet.width / 9.);
        let columns = (sheet.width / tile).ceil() as usize + 2;
        let around = columns as f32 * tile;
        let mut copies: HashMap<usize, usize> = HashMap::new();
        let mut spots = Vec::with_capacity(rows * columns);
        for row in 0..rows {
            let towards = match row % 2 {
                0 => 1.,
                _ => -1.,
            };
            for column in 0..columns {
                // a step that shares no factor with most counts keeps a cover away from its copies
                let index = (row * columns + column + row * 3) % self.wall.len();
                let copy = copies.entry(index).or_default();
                let key = Key {
                    cover: self.wall[index].clone(),
                    copy: *copy,
                };
                *copy += 1;
                let x = (column as f32 * tile + towards * DRIFT * time).rem_euclid(around) - tile;
                spots.push(Spot {
                    key,
                    place: Place {
                        x: x + WALL_GAP / 2.,
                        y: row as f32 * tile + WALL_GAP / 2.,
                        side: tile - WALL_GAP,
                        shown: 1.,
                    },
                    delay: (row + column) as f32 * 0.03,
                });
            }
        }
        spots
    }

    /// What stands on `slide` besides the covers. The card's buttons come from the view.
    pub fn draw(
        &self,
        slide: Slide,
        frame: &Frame,
        window: &mut Window,
        cx: &App,
    ) -> Vec<AnyElement> {
        let recap = &*self.recap;
        match slide {
            Slide::Intro => intro(recap, frame, window),
            Slide::Time => time(recap, frame, window),
            Slide::Artist => self.artist(frame, window),
            Slide::Songs => songs(recap, frame, cx),
            Slide::Albums => albums(recap, frame),
            Slide::Genres => genres(recap, frame, window),
            Slide::Hours => hours(recap, frame, window),
            Slide::Days => days(recap, frame, window),
            Slide::Moments => told_moments(recap, frame),
            Slide::New => new(recap, frame, window),
            Slide::Card => Vec::new(),
        }
    }

    fn artist(&self, frame: &Frame, window: &Window) -> Vec<AnyElement> {
        let recap = &*self.recap;
        let Some(artist) = recap.artists.first() else {
            return Vec::new();
        };
        let sheet = frame.sheet;
        let (y, side) = sheet.pick((132., 460.), (84., 300.));
        let portrait = self.portrait.clone().map(|portrait| {
            div()
                .absolute()
                .left(px(sheet.x(sheet.margin())))
                .top(px(sheet.y(y)))
                .opacity(frame.entered(0.9))
                .child(
                    Artwork::new(Some(portrait))
                        .size(sheet.px(side))
                        .sampled_at(sheet.px(side))
                        .overlay(),
                )
                .into_any_element()
        });
        let (x, room) = sheet.pick((584., 632.), (24., 432.));
        let top = sheet.pick(128., 398.);
        let size = frame.fitted(
            &artist.name,
            sheet.pick(88., 52.),
            sheet.pick(44., 30.),
            room,
            window,
        );
        let mut drawn: Vec<AnyElement> = portrait.into_iter().collect();
        drawn.push(
            frame
                .line(x, top, room, 0.1, frame.quiet(sheet.pick(22., 17.)))
                .child(said(recap, "recap-artist-year", "recap-artist-month"))
                .into_any_element(),
        );
        drawn.push(
            frame
                .line(
                    x,
                    top + sheet.pick(34., 24.),
                    room,
                    0.16,
                    frame.strong(size),
                )
                .child(artist.name.clone())
                .into_any_element(),
        );
        drawn.push(
            frame
                .line(
                    x,
                    top + sheet.pick(42., 28.) + size * 1.15,
                    room,
                    0.24,
                    frame.quiet(sheet.pick(20., 16.)).colored(frame.accent),
                )
                .child(format!("{}, {}", plays(artist.plays), runtime(artist.time)))
                .into_any_element(),
        );
        for (index, runner_up) in recap.artists.iter().take(PLACES).enumerate().skip(1) {
            let (x, y) = runner(sheet, index);
            let delay = 0.3 + index as f32 * 0.06;
            let right = sheet.pick(1216., 456.);
            let taken = sheet.pick(190., 130.);
            drawn.push(
                frame
                    .line(
                        x + 60.,
                        y + 8.,
                        right - taken - x - 60.,
                        delay,
                        frame.plain(21.),
                    )
                    .child(runner_up.name.clone())
                    .into_any_element(),
            );
            drawn.push(
                frame
                    .line(right - taken, y + 10., taken, delay, frame.quiet(17.))
                    .text_right()
                    .child(plays(runner_up.plays))
                    .into_any_element(),
            );
        }
        drawn
    }

    /// Everything the slide says in words, for whoever cannot see it.
    pub fn spoken(&self, slide: Slide) -> SharedString {
        let recap = &*self.recap;
        let ranked = |heading: SharedString, names: Vec<String>| -> Vec<String> {
            let mut said = vec![heading.to_string()];
            said.extend(names);
            said
        };
        let song = |song: &Song| format!("{}, {}", song.track.name, song.track.artists);
        let words: Vec<String> = match slide {
            Slide::Intro => vec![
                period_name(recap.period),
                said(recap, "recap-intro-year", "recap-intro-month").to_string(),
            ],
            Slide::Time => vec![total(recap), nonstop(recap).unwrap_or_default().to_string()],
            Slide::Artist => ranked(
                said(recap, "recap-artist-year", "recap-artist-month"),
                recap
                    .artists
                    .iter()
                    .take(PLACES)
                    .map(|artist| format!("{}, {}", artist.name, plays(artist.plays)))
                    .collect(),
            ),
            Slide::Songs => ranked(
                said(recap, "recap-songs-year", "recap-songs-month"),
                recap
                    .songs
                    .iter()
                    .take(PLACES)
                    .map(|top| format!("{}, {}", song(top), plays(top.plays)))
                    .collect(),
            ),
            Slide::Albums => ranked(
                said(recap, "recap-albums-year", "recap-albums-month"),
                recap
                    .albums
                    .iter()
                    .take(PLACES)
                    .map(|album| format!("{}, {}", album.name, album.artists))
                    .collect(),
            ),
            Slide::Genres => ranked(
                t!("recap-genres"),
                recap
                    .genres
                    .iter()
                    .map(|genre| format!("{}, {}", genre.name, percent(genre.share)))
                    .collect(),
            ),
            Slide::Hours => {
                let shares = recap.parts();
                let parts = part_names().into_iter().zip(shares);
                let hour = recap.favourite_hour().unwrap_or_default();
                ranked(
                    t!("recap-hour"),
                    std::iter::once(format!("{hour}:00"))
                        .chain(parts.map(|(part, share)| format!("{part}, {}", percent(share))))
                        .collect(),
                )
            }
            Slide::Days => facts(recap)
                .into_iter()
                .flat_map(|fact| [fact.label.to_string(), fact.value, fact.note])
                .collect(),
            Slide::Moments => moments(recap)
                .into_iter()
                .flat_map(|moment| {
                    let name = format!("{}, {}", moment.track.name, moment.track.artists);
                    [moment.label.to_string(), name, moment.note]
                })
                .collect(),
            Slide::New => {
                let found = recap.discoveries.as_ref();
                let count_ = found.map_or(0, |new| new.count);
                let names = found
                    .iter()
                    .flat_map(|new| new.artists.iter().map(|artist| artist.name.clone()))
                    .collect();
                ranked(
                    format!("{} {}", count(count_ as u64), new_label(count_)).into(),
                    names,
                )
            }
            Slide::Card => vec![total(recap)],
        };
        let words: Vec<String> = words.into_iter().filter(|word| !word.is_empty()).collect();
        words.join(". ").into()
    }
}

/// The places collected for a slide, given in units of its sheet.
struct Spots {
    sheet: Sheet,
    all: Vec<Spot>,
}

impl Spots {
    fn put(&mut self, cover: Option<&Arc<str>>, x: f32, y: f32, side: f32, delay: f32) {
        let Some(cover) = cover else {
            return;
        };
        let copy = self
            .all
            .iter()
            .filter(|spot| spot.key.cover == *cover)
            .count();
        self.all.push(Spot {
            key: Key {
                cover: cover.clone(),
                copy,
            },
            place: Place {
                x: self.sheet.x(x),
                y: self.sheet.y(y),
                side: self.sheet.span(side),
                shown: 1.,
            },
            delay,
        });
    }
}

/// The foot and the width of the columns the top songs stand on.
const COLUMN_FOOT: f32 = 566.;
const COLUMN_WIDTH: f32 = 176.;
const COLUMN_STEP: f32 = 244.;

fn column(index: usize) -> f32 {
    64. + index as f32 * COLUMN_STEP
}

/// How high the column of `song` stands once it has grown.
fn rise(recap: &Recap, song: &Song) -> f32 {
    let most = recap.songs.first().map_or(1, |top| top.plays).max(1);
    COLUMN.0 + COLUMN.1 * song.plays as f32 / most as f32
}

/// The top of a song's row on a tall sheet.
fn song_row(index: usize) -> f32 {
    152. + index as f32 * 124.
}

/// Where the cover of the artist in place `index` stands, below the leading one.
fn runner(sheet: Sheet, index: usize) -> (f32, f32) {
    let row = index as f32 - 1.;
    sheet.pick((584., 356. + row * 60.), (24., 536. + row * 58.))
}

fn album_place(sheet: Sheet, index: usize) -> (f32, f32, f32) {
    match (sheet.tall, index) {
        (false, _) => {
            let side = ALBUM_SIDES[index.min(PLACES - 1)];
            let before: f32 = ALBUM_SIDES[..index.min(PLACES)].iter().sum();
            let x = 64. + before + index as f32 * ALBUM_GAP;
            (x, 500. - side, side)
        }
        (true, 0) => (24., 146., 208.),
        (true, _) => (24., 376. + (index as f32 - 1.) * 102., 86.),
    }
}

fn moment_place(sheet: Sheet, index: usize) -> (f32, f32, f32) {
    let step = index as f32;
    sheet.pick(
        (64. + step * 596., 132., 320.),
        (24., 96. + step * 350., 210.),
    )
}

/// How many new artists the sheet has room for, and where each stands.
fn new_artists(recap: &Recap, sheet: Sheet) -> &[Artist] {
    let artists = recap
        .discoveries
        .as_ref()
        .map_or(&[][..], |new| new.artists.as_slice());
    let most = match sheet.pick(10, 9) {
        most if artists.len() >= most => most,
        // only whole rows, once there is more than one
        most => match artists.len() / (most / sheet.pick(2, 3)) {
            0 => artists.len(),
            rows => rows * (most / sheet.pick(2, 3)),
        },
    };
    &artists[..most]
}

fn new_place(sheet: Sheet, index: usize) -> (f32, f32, f32) {
    let across = sheet.pick(5, 3);
    let (row, column) = ((index / across) as f32, (index % across) as f32);
    sheet.pick(
        (64. + column * 236., 300. + row * 200., 148.),
        (24. + column * 148., 268. + row * 174., 128.),
    )
}

/// `year` or `month`, whichever the recap is of, in the active language.
fn said(recap: &Recap, year: &str, month: &str) -> SharedString {
    let key = match recap.period {
        Period::Year(_) => year,
        Period::Month(..) => month,
    };
    i18n::lookup(key, None)
}

fn plays(count: usize) -> SharedString {
    t!("stats-plays", count = count)
}

/// A day of the year in words, such as "October 14".
pub(super) fn day(date: Date) -> SharedString {
    let mut args = i18n::FluentArgs::new();
    args.set("day", i64::from(date.day()));
    i18n::lookup(&format!("day-month-{}", date.month()), Some(&args))
}

fn minutes(recap: &Recap) -> u64 {
    recap.time.as_secs() / 60
}

/// The mark of a number that is worked out rather than timed.
fn about(recap: &Recap) -> &'static str {
    match recap.timed {
        true => "",
        false => "≈ ",
    }
}

fn total(recap: &Recap) -> String {
    let minutes = minutes(recap);
    let unit = t!("recap-minutes-unit", count = minutes);
    format!("{}{} {unit}", about(recap), count(minutes))
}

/// The time as one stretch of days and hours, once it is an hour long.
fn nonstop(recap: &Recap) -> Option<SharedString> {
    let hours = recap.time.as_secs() / 3600;
    let (days, rest) = (hours / 24, hours % 24);
    let days = (days > 0).then(|| t!("recap-days", count = days).to_string());
    let rest = (rest > 0).then(|| t!("recap-hours", count = rest).to_string());
    let parts: Vec<String> = days.into_iter().chain(rest).collect();
    (!parts.is_empty()).then(|| t!("recap-nonstop", time = parts.join(" ")))
}

fn part_names() -> [SharedString; 4] {
    [
        t!("recap-morning"),
        t!("recap-day"),
        t!("recap-evening"),
        t!("recap-night"),
    ]
}

fn new_label(count: usize) -> SharedString {
    t!("recap-new", count = count)
}

fn busiest_song(recap: &Recap) -> Option<&Track> {
    recap.busiest.as_ref()?.song.as_ref()
}

/// A number about the days with what it is called and what goes with it.
struct Fact {
    label: SharedString,
    value: String,
    note: String,
}

/// The longest streak and the busiest day.
fn facts(recap: &Recap) -> Vec<Fact> {
    let streak = recap.streak.map(|streak| Fact {
        label: t!("recap-streak"),
        value: t!("recap-card-streak", count = streak.days).to_string(),
        note: format!("{} – {}", day(streak.first), day(streak.last)),
    });
    let busiest = recap.busiest.as_ref().map(|busiest| Fact {
        label: t!("recap-busiest"),
        value: day(busiest.day.date).to_string(),
        note: match &busiest.song {
            Some(song) => format!("{}. {}", runtime(busiest.day.time), song.name),
            None => runtime(busiest.day.time).to_string(),
        },
    });
    streak.into_iter().chain(busiest).collect()
}

/// A song with the moment it stands for.
struct Moment<'a> {
    label: SharedString,
    track: &'a Track,
    note: String,
}

fn moments(recap: &Recap) -> Vec<Moment<'_>> {
    let first = recap.first.as_ref().map(|(track, date)| Moment {
        label: said(recap, "recap-first-year", "recap-first-month"),
        track,
        note: day(*date).to_string(),
    });
    let repeated = recap.repeated.as_ref().map(|repeated| Moment {
        label: t!("recap-repeated"),
        track: &repeated.track,
        note: format!(
            "{}, {}",
            t!("recap-times", count = repeated.plays),
            day(repeated.date)
        ),
    });
    first.into_iter().chain(repeated).collect()
}

/// The colour of a cover as a flat accent that stands apart from the ground, or the text colour
/// for one that has none.
pub(super) fn accent(cover: Option<&Arc<str>>, theme: &ui::Theme, cx: &App) -> Hsla {
    let palette = cover.and_then(|cover| cover_palette(cover, cx));
    let Some(tint) = palette.and_then(|palette| palette.primary) else {
        return theme.foreground;
    };
    let light = match theme.background.l < 0.5 {
        true => tint.l.clamp(0.56, 0.72),
        false => tint.l.clamp(0.34, 0.5),
    };
    Hsla {
        s: tint.s.clamp(0.4, 0.95),
        l: light,
        a: 1.,
        ..tint
    }
}

/// Black or white, whichever reads better on `fill`.
fn ink(fill: Hsla) -> Hsla {
    match contrast(gpui::black(), fill) >= contrast(gpui::white(), fill) {
        true => gpui::black(),
        false => gpui::white(),
    }
}

fn intro(recap: &Recap, frame: &Frame, window: &Window) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let name = period_name(recap.period);
    let size = frame.fitted(
        &name,
        sheet.pick(210., 150.),
        40.,
        sheet.pick(860., 384.),
        window,
    );
    let plate = frame.entered(0.25);
    // Every letter rises out of the line on its own, the way a departure board turns.
    let letters = name.chars().enumerate().map(|(index, letter)| {
        let risen = frame.grown(0.35 + index as f32 * 0.07, 0.9);
        let letter = match letter {
            ' ' => "\u{A0}".to_owned(),
            letter => letter.to_string(),
        };
        div()
            .relative()
            .top(sheet.px((1. - risen) * size * 1.1))
            .child(letter)
    });
    let strong = frame.strong(size);
    vec![
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .px(sheet.px(sheet.pick(52., 24.)))
                    .pt(sheet.px(sheet.pick(18., 14.)))
                    .pb(sheet.px(sheet.pick(34., 24.)))
                    .rounded(frame.theme.radius)
                    .bg(ground(frame))
                    .opacity(plate)
                    .child(
                        div()
                            .flex()
                            .h(sheet.px(size * 1.15))
                            .overflow_hidden()
                            .text_size(sheet.px(size))
                            .line_height(sheet.px(size * 1.15))
                            .font_weight(strong.weight)
                            .text_color(frame.accent)
                            .children(letters),
                    )
                    .child(
                        div()
                            .text_size(sheet.px(sheet.pick(28., 21.)))
                            .font_weight(frame.plain(1.).weight)
                            .text_color(frame.theme.foreground)
                            .opacity(frame.entered(0.9))
                            .child(said(recap, "recap-intro-year", "recap-intro-month")),
                    ),
            )
            .into_any_element(),
    ]
}

fn time(recap: &Recap, frame: &Frame, window: &Window) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let minutes = minutes(recap);
    let about = about(recap);
    let whole = format!("{about}{}", count(minutes));
    let room = sheet.pick(700., sheet.room());
    let size = frame.fitted(&whole, sheet.pick(170., 112.), 40., room, window);
    let counted = (minutes as f64 * f64::from(frame.grown(0.1, 1.8))).round() as u64;
    let margin = sheet.margin();
    let top = sheet.pick(76., 84.);
    let below = top + size * 1.12;
    let mut drawn = vec![
        frame
            .line(margin, top, sheet.room(), 0., frame.strong(size))
            .font_features(tabular())
            .child(format!("{about}{}", count(counted)))
            .into_any_element(),
        frame
            .line(margin, below, room, 0.12, frame.plain(sheet.pick(32., 24.)))
            .child(t!("recap-minutes-unit", count = minutes))
            .into_any_element(),
    ];
    if let Some(nonstop) = nonstop(recap) {
        drawn.push(
            frame
                .line(
                    margin,
                    below + sheet.pick(46., 34.),
                    room,
                    0.2,
                    frame.quiet(sheet.pick(20., 16.)),
                )
                .child(nonstop)
                .into_any_element(),
        );
    }
    let facts = [
        (
            recap.song_count,
            t!("recap-songs-heard", count = recap.song_count),
        ),
        (
            recap.artist_count,
            t!("recap-artists-heard", count = recap.artist_count),
        ),
    ];
    for (index, (number, label)) in facts.into_iter().enumerate() {
        let step = index as f32;
        let (x, y, width) = sheet.pick(
            (836. + step * 198., 112., 188.),
            (24. + step * 216., 296., 208.),
        );
        let delay = 0.3 + step * 0.08;
        let size = sheet.pick(52., 30.);
        drawn.push(
            frame
                .line(x, y, width, delay, frame.strong(size))
                .child(count(number as u64))
                .into_any_element(),
        );
        drawn.push(
            frame
                .line(
                    x,
                    y + size * 1.2,
                    width,
                    delay,
                    frame.quiet(sheet.pick(18., 15.)),
                )
                .child(label)
                .into_any_element(),
        );
    }
    drawn.extend(charts::spread(recap, frame));
    drawn
}

fn songs(recap: &Recap, frame: &Frame, cx: &App) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let most = recap.songs.first().map_or(1, |top| top.plays).max(1);
    let mut drawn = vec![
        frame
            .heading(said(recap, "recap-songs-year", "recap-songs-month"))
            .into_any_element(),
    ];
    for (index, song) in recap.songs.iter().take(PLACES).enumerate() {
        let step = index as f32;
        let delay = 0.25 + step * 0.08;
        let fill = accent(song.track.cover.as_ref(), &frame.theme, cx);
        let counted = (song.plays as f32 * frame.grown(delay, 1.2)).round() as u64;
        if sheet.tall {
            let (y, x) = (song_row(index), 136.);
            let width = 250. * song.plays as f32 / most as f32;
            drawn.push(
                frame
                    .line(x, y + 4., 320., delay, frame.plain(20.))
                    .child(song.track.name.clone())
                    .into_any_element(),
            );
            drawn.push(
                frame
                    .line(x, y + 31., 320., delay, frame.quiet(15.))
                    .child(song.track.artists.to_string())
                    .into_any_element(),
            );
            let grown = width * frame.grown(delay, 1.);
            drawn.push(
                block(sheet, x, y + 66., grown.max(4.), 12., fill)
                    .rounded(px(2.))
                    .into_any_element(),
            );
            drawn.push(
                frame
                    .line(x + grown + 10., y + 60., 80., delay, frame.plain(17.))
                    .child(count(counted))
                    .into_any_element(),
            );
            continue;
        }
        let x = column(index);
        // the column grows up under the cover that lands on it
        let height = rise(recap, song) * frame.grown(delay - 0.2, 1.);
        drawn.push(
            block(sheet, x, COLUMN_FOOT - height, COLUMN_WIDTH, height, fill).into_any_element(),
        );
        drawn.push(
            frame
                .line(
                    x,
                    COLUMN_FOOT - 40.,
                    COLUMN_WIDTH,
                    delay + 0.2,
                    frame.strong(26.).colored(ink(fill)),
                )
                .text_center()
                .child(count(counted))
                .into_any_element(),
        );
        drawn.push(
            frame
                .line(
                    x,
                    COLUMN_FOOT + 14.,
                    COLUMN_STEP - 24.,
                    delay,
                    frame.plain(20.),
                )
                .child(song.track.name.clone())
                .into_any_element(),
        );
        drawn.push(
            frame
                .line(
                    x,
                    COLUMN_FOOT + 42.,
                    COLUMN_STEP - 24.,
                    delay,
                    frame.quiet(16.),
                )
                .child(song.track.artists.to_string())
                .into_any_element(),
        );
    }
    drawn
}

/// A flat box at a place of the design.
pub(super) fn block(
    sheet: Sheet,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    fill: Hsla,
) -> gpui::Div {
    div()
        .absolute()
        .left(px(sheet.x(x)))
        .top(px(sheet.y(y)))
        .w(sheet.px(width))
        .h(sheet.px(height))
        .bg(fill)
}

fn albums(recap: &Recap, frame: &Frame) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let mut drawn = vec![
        frame
            .heading(said(recap, "recap-albums-year", "recap-albums-month"))
            .into_any_element(),
    ];
    for (index, album) in recap.albums.iter().take(PLACES).enumerate() {
        let (x, y, side) = album_place(sheet, index);
        let delay = 0.25 + index as f32 * 0.07;
        let (x, y, width) = match (sheet.tall, index) {
            // the last cover is the smallest, and nothing stands beside its words
            (false, _) if index == PLACES - 1 => (x, y + side + 14., side + 56.),
            (false, _) => (x, y + side + 14., side),
            (true, _) => (x + side + 16., y + 4., 432. - side - 16.),
        };
        let size = match index {
            0 => 22.,
            _ => 18.,
        };
        drawn.push(
            frame
                .line(x, y, width, delay, frame.plain(size))
                .child(album.name.to_string())
                .into_any_element(),
        );
        drawn.push(
            frame
                .line(x, y + size * 1.35, width, delay, frame.quiet(15.))
                .child(album.artists.to_string())
                .into_any_element(),
        );
        drawn.push(
            frame
                .line(x, y + size * 1.35 + 22., width, delay, frame.quiet(15.))
                .child(plays(album.plays))
                .into_any_element(),
        );
    }
    drawn
}

fn genres(recap: &Recap, frame: &Frame, window: &Window) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let top = recap
        .genres
        .first()
        .map_or(1., |genre| genre.share)
        .max(0.01);
    let most = sheet.pick(116., 62.);
    let room = sheet.room() - sheet.pick(210., 104.);
    let mut sizes: Vec<f32> = recap
        .genres
        .iter()
        .map(|genre| {
            let size = (most * (genre.share / top).sqrt()).max(sheet.pick(34., 26.));
            frame.fitted(&genre.name, size, 16., room, window)
        })
        .collect();
    let (start, foot) = sheet.pick((150., 690.), (152., 770.));
    let tall: f32 = sizes.iter().map(|size| size * 1.2).sum();
    let shrink = ((foot - start) / tall.max(1.)).min(1.);
    sizes.iter_mut().for_each(|size| *size *= shrink);
    let mut drawn = vec![frame.heading(t!("recap-genres")).into_any_element()];
    let mut y = start;
    for (index, (genre, size)) in recap.genres.iter().zip(sizes).enumerate() {
        let delay = 0.1 + index as f32 * 0.09;
        let color = match index {
            0 => frame.accent,
            _ => frame.theme.foreground.opacity(1. - index as f32 * 0.09),
        };
        let mut name = frame.strong(size).colored(color);
        name.leading = 1.2;
        let mut letters = genre.name.chars();
        let titled: String = letters
            .next()
            .into_iter()
            .flat_map(char::to_uppercase)
            .chain(letters)
            .collect();
        drawn.push(
            frame
                .line(sheet.margin(), y, room, delay, name)
                .child(titled)
                .into_any_element(),
        );
        let share = genre.share * frame.grown(delay, 1.3);
        let small = (size * 0.5).clamp(sheet.pick(22., 18.), 48.);
        let width = sheet.pick(200., 96.);
        drawn.push(
            frame
                .line(
                    sheet.margin() + sheet.room() - width,
                    y + (size * 1.2 - small * 1.15) / 2.,
                    width,
                    delay,
                    frame.strong(small).colored(frame.theme.muted_foreground),
                )
                .text_right()
                .font_features(tabular())
                .child(percent(share))
                .into_any_element(),
        );
        y += size * 1.2;
    }
    drawn
}

fn hours(recap: &Recap, frame: &Frame, window: &Window) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let hour = recap.favourite_hour().unwrap_or_default();
    let mut drawn = charts::clock(recap, frame);
    let (x, y, width) = sheet.pick((700., 140., 516.), (24., 482., 432.));
    let clock = format!("{hour}:00");
    let size = frame.fitted(&clock, sheet.pick(132., 72.), 30., width, window);
    drawn.push(
        frame
            .line(x, y, width, 0.1, frame.quiet(sheet.pick(22., 17.)))
            .child(t!("recap-hour"))
            .into_any_element(),
    );
    drawn.push(
        frame
            .line(
                x,
                y + sheet.pick(30., 22.),
                width,
                0.16,
                frame.strong(size).colored(frame.accent),
            )
            .child(clock)
            .into_any_element(),
    );
    let shares = recap.parts();
    let top = shares.iter().copied().fold(0.01, f32::max);
    let (first, step) = sheet.pick((386., 56.), (616., 38.));
    let names = sheet.pick(140., 110.);
    let long = width - names - 76.;
    for (index, (name, share)) in part_names().into_iter().zip(shares).enumerate() {
        let y = first + index as f32 * step;
        let delay = 0.35 + index as f32 * 0.07;
        drawn.push(
            frame
                .line(x, y, names, delay, frame.plain(sheet.pick(20., 17.)))
                .child(name)
                .into_any_element(),
        );
        let grown = (long * share / top * frame.grown(delay, 1.)).max(3.);
        let height = sheet.pick(14., 10.);
        let middle = y + sheet.pick(13., 11.) - height / 2.;
        let fill = match share >= top {
            true => frame.accent,
            false => frame.theme.foreground.opacity(0.22),
        };
        drawn.push(
            block(sheet, x + names, middle, grown, height, fill)
                .rounded(px(2.))
                .into_any_element(),
        );
        drawn.push(
            frame
                .line(
                    x + width - 70.,
                    y,
                    70.,
                    delay,
                    frame.quiet(sheet.pick(18., 15.)),
                )
                .text_right()
                .child(percent(share))
                .into_any_element(),
        );
    }
    drawn
}

fn days(recap: &Recap, frame: &Frame, window: &Window) -> Vec<AnyElement> {
    let mut drawn = vec![frame.heading(t!("recap-day-by-day")).into_any_element()];
    drawn.extend(charts::calendar(recap, frame));
    let covered = busiest_song(recap).is_some_and(|track| track.cover.is_some());
    let last = facts(recap).len().saturating_sub(1);
    for (index, fact) in facts(recap).into_iter().enumerate() {
        let busiest = index == last && recap.busiest.is_some();
        let (x, y, width) = charts::fact_place(frame.sheet, recap, busiest, covered);
        let delay = 0.45 + index as f32 * 0.1;
        let small = frame.sheet.pick(20., 16.);
        let size = frame.fitted(&fact.value, frame.sheet.pick(50., 34.), 18., width, window);
        drawn.push(
            frame
                .line(x, y, width, delay, frame.quiet(small))
                .child(fact.label)
                .into_any_element(),
        );
        drawn.push(
            frame
                .line(x, y + small * 1.5, width, delay, frame.strong(size))
                .child(fact.value)
                .into_any_element(),
        );
        drawn.push(
            frame
                .line(
                    x,
                    y + small * 1.5 + size * 1.25,
                    width,
                    delay,
                    frame.quiet(small),
                )
                .child(fact.note)
                .into_any_element(),
        );
    }
    drawn
}

fn told_moments(recap: &Recap, frame: &Frame) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let mut drawn = Vec::new();
    for (index, moment) in moments(recap).into_iter().enumerate() {
        let (x, y, side) = moment_place(sheet, index);
        let delay = 0.2 + index as f32 * 0.12;
        let (x, y, width) = sheet.pick((x, y + side + 22., 556.), (x, y + side + 12., 432.));
        let lines = [
            (moment.label, frame.quiet(sheet.pick(20., 16.))),
            (
                moment.track.name.clone().into(),
                frame.strong(sheet.pick(38., 25.)),
            ),
            (
                moment.track.artists.to_string().into(),
                frame.quiet(sheet.pick(20., 16.)),
            ),
            (
                moment.note.into(),
                frame.plain(sheet.pick(20., 16.)).colored(frame.accent),
            ),
        ];
        let mut y = y;
        for (text, type_) in lines {
            let text: SharedString = text;
            drawn.push(
                frame
                    .line(x, y, width, delay, type_)
                    .child(text)
                    .into_any_element(),
            );
            y += type_.size * type_.leading + 2.;
        }
    }
    drawn
}

fn new(recap: &Recap, frame: &Frame, window: &Window) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let whole = recap.discoveries.as_ref().map_or(0, |new| new.count);
    let margin = sheet.margin();
    let size = frame.fitted(
        &count(whole as u64),
        sheet.pick(150., 100.),
        40.,
        sheet.pick(520., 300.),
        window,
    );
    let counted = (whole as f32 * frame.grown(0.05, 1.4)).round() as u64;
    let top = sheet.pick(66., 84.);
    let mut drawn = vec![
        frame
            .line(
                margin,
                top,
                sheet.room(),
                0.,
                frame.strong(size).colored(frame.accent),
            )
            .font_features(tabular())
            .child(count(counted))
            .into_any_element(),
        frame
            .line(
                margin,
                top + size * 1.1,
                sheet.room(),
                0.1,
                frame.plain(sheet.pick(30., 23.)),
            )
            .child(new_label(whole))
            .into_any_element(),
    ];
    for (index, artist) in new_artists(recap, sheet).iter().enumerate() {
        let (x, y, side) = new_place(sheet, index);
        let width = sheet.pick(212., 134.);
        drawn.push(
            frame
                .line(
                    x,
                    y + side + 10.,
                    width,
                    0.3 + index as f32 * 0.05,
                    frame.plain(sheet.pick(18., 15.)),
                )
                .child(artist.name.clone())
                .into_any_element(),
        );
    }
    drawn
}

/// The page colour as a solid ground, whatever the window lets through.
pub(super) fn ground(frame: &Frame) -> Hsla {
    Hsla {
        a: 1.,
        ..frame.theme.background
    }
}

/// The time a bar of the spread stands for, for its label.
pub(super) fn short(time: Duration) -> SharedString {
    let hours = (time.as_secs() + 1800) / 3600;
    match hours {
        0 => t!("recap-minutes-short", count = time.as_secs() / 60),
        _ => t!("recap-hours-short", count = hours),
    }
}
