//! What a year or a month of listening adds up to: how long, who and what most of all, when, and
//! what was new. Everything is worked out from the plays the history keeps on this computer.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::Hash;
use std::sync::Arc;
use std::time::Duration;

use jiff::civil::{Date, Weekday, date};
use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan as _};
use music::{ItemId, Track};

/// The least a listen lasts to count as one rather than as a skip. A song shorter than twice
/// this counts once half of it has played.
const LEAST: Duration = Duration::from_secs(30);
/// How many listens and different songs a period needs before anything is told about it.
const SHORT_PLAYS: usize = 10;
/// How many listens and different songs it takes for the whole story.
const FULL_PLAYS: usize = 60;
const FULL_SONGS: usize = 12;
/// How many places each ranking keeps.
const SONGS: usize = 50;
const ARTISTS: usize = 10;
const ALBUMS: usize = 6;
const GENRES: usize = 6;
const NEW_ARTISTS: usize = 10;
/// The least songs of one album that make it an album listened to rather than one song of it.
const ALBUM_SONGS: usize = 2;
/// The share of the listens that has to name a genre before genres say anything.
const GENRES_KNOWN: f32 = 0.3;
/// How many plays of one song within a day make it a song on repeat.
const REPEATS: usize = 3;
/// The least days in a row that make a streak.
const STREAK: usize = 3;
/// How long the history has to have run before a name in it for the first time counts as new.
/// Everything is new in the first weeks of a history.
const SETTLING_DAYS: i32 = 30;

/// The stretch of time a recap tells about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Period {
    Year(i16),
    Month(i16, i8),
}

impl Period {
    /// The year the period is or lies in.
    pub fn year(self) -> i16 {
        match self {
            Self::Year(year) | Self::Month(year, _) => year,
        }
    }

    /// Its first day and the first day after it.
    pub fn days(self) -> (Date, Date) {
        let (first, length) = match self {
            Self::Year(year) => (date(year.clamp(1, 9998), 1, 1), 1.year()),
            Self::Month(year, month) => {
                (date(year.clamp(1, 9998), month.clamp(1, 12), 1), 1.month())
            }
        };
        let end = first.checked_add(length).unwrap_or(first);
        (first, end)
    }

    /// When it starts and ends in `zone`, in Unix milliseconds. The end is not part of it.
    pub fn span(self, zone: &TimeZone) -> (i64, i64) {
        let (first, end) = self.days();
        (midnight(first, zone), midnight(end, zone))
    }

    pub fn contains(self, day: Date) -> bool {
        let (first, end) = self.days();
        first <= day && day < end
    }
}

/// One listen as the history keeps it.
#[derive(Clone, Debug, Default)]
pub struct Play {
    pub track: Track,
    /// The slug of the provider the track is from.
    pub provider: Arc<str>,
    /// When it began, in Unix milliseconds.
    pub at: i64,
    /// How long it was really heard, or `None` for a listen nobody timed.
    pub heard: Option<Duration>,
}

/// A song and how much it was played.
#[derive(Clone, Debug, PartialEq)]
pub struct Song {
    pub track: Track,
    pub provider: Arc<str>,
    pub plays: usize,
    pub time: Duration,
}

/// An artist and how much they were played.
#[derive(Clone, Debug, PartialEq)]
pub struct Artist {
    pub name: String,
    /// Their page at `provider`, when the songs named one.
    pub id: Option<ItemId>,
    pub provider: Arc<str>,
    pub plays: usize,
    pub time: Duration,
    /// How many different songs of theirs were played.
    pub songs: usize,
    /// The cover of the song of theirs played most.
    pub cover: Option<Arc<str>>,
}

/// An album and how much of it was played.
#[derive(Clone, Debug, PartialEq)]
pub struct Album {
    pub name: Arc<str>,
    pub artists: Arc<str>,
    pub id: Option<ItemId>,
    pub provider: Arc<str>,
    pub cover: Option<Arc<str>>,
    pub plays: usize,
    pub time: Duration,
    pub songs: usize,
}

/// A genre and its share of the listens that name one.
#[derive(Clone, Debug, PartialEq)]
pub struct Genre {
    pub name: String,
    pub plays: usize,
    pub share: f32,
}

/// One day with music in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day {
    pub date: Date,
    pub plays: usize,
    pub time: Duration,
}

/// One month of the year and the song played most in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Month {
    pub time: Duration,
    pub song: Option<Track>,
}

/// The day with the most music, and the song played most on it once one came up twice.
#[derive(Clone, Debug, PartialEq)]
pub struct Busiest {
    pub day: Day,
    pub song: Option<Track>,
}

/// The song played most times within one day.
#[derive(Clone, Debug, PartialEq)]
pub struct Repeated {
    pub track: Track,
    pub date: Date,
    pub plays: usize,
}

/// The longest run of days in a row that all had music.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Streak {
    pub first: Date,
    pub last: Date,
    pub days: usize,
}

/// The artists heard for the first time, the most played first.
#[derive(Clone, Debug, PartialEq)]
pub struct Discoveries {
    pub count: usize,
    pub artists: Vec<Artist>,
}

/// How much there is to tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// Next to nothing was played.
    Empty,
    /// Enough for the totals and the songs played most.
    Short,
    Full,
}

/// Everything told about one period.
#[derive(Clone, Debug, PartialEq)]
pub struct Recap {
    pub period: Period,
    /// The time spent listening, skips included.
    pub time: Duration,
    /// Whether every listen was timed. Without it `time` is worked out from the songs' lengths
    /// and from when the next song began.
    pub timed: bool,
    pub plays: usize,
    /// How many different songs and artists were played.
    pub song_count: usize,
    pub artist_count: usize,
    /// The songs, artists, albums and genres played most, the most first.
    pub songs: Vec<Song>,
    pub artists: Vec<Artist>,
    pub albums: Vec<Album>,
    pub genres: Vec<Genre>,
    /// The days with music, in order.
    pub days: Vec<Day>,
    /// The time by the hour a listen began in.
    pub hours: [Duration; 24],
    /// The months of the year from January on. Those outside of the period hold nothing.
    pub months: [Month; 12],
    pub busiest: Option<Busiest>,
    pub first: Option<(Track, Date)>,
    pub repeated: Option<Repeated>,
    pub streak: Option<Streak>,
    pub discoveries: Option<Discoveries>,
}

impl Recap {
    /// Works `plays` out for `period`. The plays may come in any order and lie outside of it.
    /// `earlier` names the artists played before the period, as [`artist_key`] spells them, and
    /// `since` is when the whole history began.
    pub fn of(
        period: Period,
        mut plays: Vec<Play>,
        earlier: &HashSet<String>,
        since: Option<i64>,
        zone: &TimeZone,
    ) -> Self {
        plays.sort_by_key(|play| play.at);
        let mut recap = Self::nothing(period);
        let mut songs: HashMap<String, Song> = HashMap::new();
        let mut artists: HashMap<String, Named> = HashMap::new();
        let mut albums: HashMap<(String, String), Shelf> = HashMap::new();
        let mut genres: HashMap<String, Genre> = HashMap::new();
        let mut days: BTreeMap<Date, Today> = BTreeMap::new();
        let mut monthly: [HashMap<String, usize>; 12] = Default::default();
        let settled = since.map(|since| {
            let first = local(since, zone).0;
            first.checked_add(SETTLING_DAYS.days()).unwrap_or(first)
        });
        let mut known: HashSet<String> = earlier.clone();
        let mut fresh: HashSet<String> = HashSet::new();
        let mut tagged = 0;
        recap.timed = true;

        for index in 0..plays.len() {
            let play = &plays[index];
            let (day, hour) = local(play.at, zone);
            if !period.contains(day) {
                continue;
            }
            let next = plays.get(index + 1).map(|next| next.at);
            let time = play.time(next);
            recap.time += time;
            recap.timed &= play.heard.is_some();
            recap.hours[hour.min(23)] += time;
            let month = usize::from(day.month().unsigned_abs() - 1).min(11);
            recap.months[month].time += time;
            let today = days.entry(day).or_default();
            today.time += time;
            if !play.counts(time) {
                continue;
            }

            let song = song_key(&play.track);
            recap.plays += 1;
            today.plays += 1;
            *today.songs.entry(song.clone()).or_default() += 1;
            *monthly[month].entry(song.clone()).or_default() += 1;
            if recap.first.is_none() {
                recap.first = Some((play.track.clone(), day));
            }

            let new_song = !songs.contains_key(&song);
            let held = songs.entry(song.clone()).or_insert_with(|| Song {
                track: play.track.clone(),
                provider: play.provider.clone(),
                plays: 0,
                time: Duration::ZERO,
            });
            held.plays += 1;
            held.time += time;
            if held.track.cover.is_none() {
                held.track.cover = play.track.cover.clone();
            }

            for (name, id) in credits(&play.track) {
                let key = artist_key(name);
                if key.is_empty() {
                    continue;
                }
                if !known.contains(&key) {
                    known.insert(key.clone());
                    if settled.is_some_and(|settled| day >= settled) {
                        fresh.insert(key.clone());
                    }
                }
                artists
                    .entry(key)
                    .or_insert_with(|| Named::new(name, &play.provider))
                    .add(id, &play.provider, &song, time);
            }

            if !play.track.album.trim().is_empty() {
                let credit = match play.track.album_artist.is_empty() {
                    true => credits(&play.track).next().map_or("", |(name, _)| name),
                    false => &play.track.album_artist,
                };
                let key = (artist_key(&play.track.album), artist_key(credit));
                let shelf = albums.entry(key).or_insert_with(|| Shelf {
                    album: Album {
                        name: play.track.album.clone(),
                        artists: Arc::from(credit),
                        id: None,
                        provider: play.provider.clone(),
                        cover: None,
                        plays: 0,
                        time: Duration::ZERO,
                        songs: 0,
                    },
                    seen: HashSet::new(),
                });
                shelf.album.plays += 1;
                shelf.album.time += time;
                shelf.seen.insert(song.clone());
                if shelf.album.id.is_none() && play.track.album_id.is_some() {
                    shelf.album.id = play.track.album_id.clone();
                    shelf.album.provider = play.provider.clone();
                }
                if shelf.album.cover.is_none() {
                    shelf.album.cover = play.track.cover.clone();
                }
            }

            let mut named = HashSet::new();
            for genre in &play.track.genres {
                let name = genre.trim();
                let key = name.to_lowercase();
                if key.is_empty() || !named.insert(key.clone()) {
                    continue;
                }
                genres
                    .entry(key)
                    .or_insert_with(|| Genre {
                        name: name.to_owned(),
                        plays: 0,
                        share: 0.,
                    })
                    .plays += 1;
            }
            tagged += usize::from(!named.is_empty());
            recap.song_count += usize::from(new_song);
        }

        recap.artist_count = artists.len();
        recap.busiest = busiest(&days, &songs);
        recap.repeated = repeated(&days, &songs);
        recap.streak = streak(&days);
        for (month, counts) in recap.months.iter_mut().zip(&monthly) {
            month.song = most(counts)
                .and_then(|(song, _)| songs.get(song))
                .map(|song| song.track.clone());
        }
        let ranked_artist = |(key, named): (String, Named)| (key, named.ranked(&songs));
        let ranked: Vec<(String, Artist)> = artists.into_iter().map(ranked_artist).collect();
        let new: Vec<Artist> = ranked
            .iter()
            .filter(|(key, _)| fresh.contains(key))
            .map(|(_, artist)| artist.clone())
            .collect();
        recap.discoveries = (!new.is_empty()).then(|| Discoveries {
            count: new.len(),
            artists: top(new, NEW_ARTISTS, |artist| {
                (artist.plays, artist.time, artist.name.clone())
            }),
        });
        recap.artists = top(
            ranked.into_iter().map(|(_, artist)| artist).collect(),
            ARTISTS,
            |artist| (artist.plays, artist.time, artist.name.clone()),
        );
        recap.albums = top(
            albums
                .into_values()
                .filter(|shelf| shelf.seen.len() >= ALBUM_SONGS)
                .map(|shelf| Album {
                    songs: shelf.seen.len(),
                    ..shelf.album
                })
                .collect(),
            ALBUMS,
            |album| (album.plays, album.time, album.name.to_string()),
        );
        recap.songs = top(songs.into_values().collect(), SONGS, |song| {
            (song.plays, song.time, song.track.name.clone())
        });
        recap.genres = shares(genres, tagged, recap.plays);
        recap.days = days
            .into_iter()
            .filter(|(_, today)| today.plays > 0)
            .map(|(date, today)| Day {
                date,
                plays: today.plays,
                time: today.time,
            })
            .collect();
        recap.timed &= recap.plays > 0;
        recap
    }

    fn nothing(period: Period) -> Self {
        Self {
            period,
            time: Duration::ZERO,
            timed: false,
            plays: 0,
            song_count: 0,
            artist_count: 0,
            songs: Vec::new(),
            artists: Vec::new(),
            albums: Vec::new(),
            genres: Vec::new(),
            days: Vec::new(),
            hours: [Duration::ZERO; 24],
            months: Default::default(),
            busiest: None,
            first: None,
            repeated: None,
            streak: None,
            discoveries: None,
        }
    }

    pub fn depth(&self) -> Depth {
        match () {
            () if self.plays < SHORT_PLAYS => Depth::Empty,
            () if self.plays < FULL_PLAYS || self.song_count < FULL_SONGS => Depth::Short,
            () => Depth::Full,
        }
    }

    /// The hour of the day with the most music, or `None` without any.
    pub fn favourite_hour(&self) -> Option<usize> {
        let most = self.hours.iter().max()?;
        (!most.is_zero())
            .then(|| self.hours.iter().position(|time| time == most))
            .flatten()
    }

    /// How the time splits over the parts of the day, as shares that add up to 1: the morning
    /// from 6, the day from 12, the evening from 18 and the night until 6.
    pub fn parts(&self) -> [f32; 4] {
        let whole: Duration = self.hours.iter().sum();
        [6..12, 12..18, 18..24, 0..6].map(|hours| {
            let part: Duration = self.hours[hours].iter().sum();
            match whole.is_zero() {
                true => 0.,
                false => part.as_secs_f32() / whole.as_secs_f32(),
            }
        })
    }

    /// The covers of the songs played most, each once, the most played first.
    pub fn covers(&self, limit: usize) -> Vec<Arc<str>> {
        let mut seen = HashSet::new();
        self.songs
            .iter()
            .filter_map(|song| song.track.cover.clone())
            .filter(|cover| seen.insert(cover.clone()))
            .take(limit)
            .collect()
    }
}

impl Play {
    /// How long it was heard. A listen nobody timed lasted as long as the song, unless another
    /// one began before its end.
    fn time(&self, next: Option<i64>) -> Duration {
        let length = self.track.duration;
        if let Some(heard) = self.heard {
            return heard;
        }
        match next {
            Some(next) => length.min(Duration::from_millis(
                next.saturating_sub(self.at).max(0).unsigned_abs(),
            )),
            None => length,
        }
    }

    /// Whether a listen of `time` counts rather than being a skip. Nothing speaks against one of
    /// a song whose length nobody knows.
    fn counts(&self, time: Duration) -> bool {
        let length = self.track.duration;
        match (self.heard, length.is_zero()) {
            (None, true) => true,
            (_, true) => time >= LEAST,
            (_, false) => time >= LEAST || time * 2 >= length,
        }
    }
}

/// The periods a history can tell about, from when its plays began, the newest first and every
/// year before its months.
pub fn periods(plays: impl IntoIterator<Item = i64>, zone: &TimeZone) -> Vec<Period> {
    let mut held = HashSet::new();
    for at in plays {
        let day = local(at, zone).0;
        held.insert(Period::Year(day.year()));
        held.insert(Period::Month(day.year(), day.month()));
    }
    let mut held: Vec<Period> = held.into_iter().collect();
    held.sort_by_key(|period| match period {
        Period::Year(year) => (Reverse(*year), Reverse(13)),
        Period::Month(year, month) => (Reverse(*year), Reverse(*month)),
    });
    held
}

/// The year to offer a recap of on `today`: the running one in December and the one before it in
/// January, when people look back.
pub fn season(today: Date) -> Option<i16> {
    match today.month() {
        12 => Some(today.year()),
        1 => Some(today.year() - 1),
        _ => None,
    }
}

/// The name an artist is told apart by, whichever provider spelled it.
pub fn artist_key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// The artists a track credits with their pages, the whole credit line as one when the track
/// does not list them apart.
pub fn credits(track: &Track) -> impl Iterator<Item = (&str, Option<&ItemId>)> {
    let whole = track.artist_refs.is_empty().then_some(&*track.artists);
    track
        .artist_refs
        .iter()
        .map(|artist| (artist.name.as_str(), artist.id.as_ref()))
        .chain(whole.map(|name| (name, None)))
        .filter(|(name, _)| !name.trim().is_empty())
}

/// What one song is told apart by, so the same song from two providers counts as one.
pub fn song_key(track: &Track) -> String {
    let artist = credits(track).next().map_or("", |(name, _)| name);
    match (track.name.trim().is_empty(), &track.id) {
        (true, Some(id)) => id.to_string(),
        _ => format!("{}\u{0}{}", artist_key(&track.name), artist_key(artist)),
    }
}

/// The day of the week the week begins with on a calendar laid out Monday first, from 0.
pub fn weekday(date: Date) -> usize {
    match date.weekday() {
        Weekday::Monday => 0,
        Weekday::Tuesday => 1,
        Weekday::Wednesday => 2,
        Weekday::Thursday => 3,
        Weekday::Friday => 4,
        Weekday::Saturday => 5,
        Weekday::Sunday => 6,
    }
}

/// What one day holds while it is counted.
#[derive(Default)]
struct Today {
    plays: usize,
    time: Duration,
    songs: HashMap<String, usize>,
}

/// An album and the songs of it counted so far.
struct Shelf {
    album: Album,
    seen: HashSet<String>,
}

/// An artist while their plays are counted, with the page each provider gave them.
struct Named {
    name: String,
    provider: Arc<str>,
    pages: HashMap<(Arc<str>, ItemId), usize>,
    plays: usize,
    time: Duration,
    songs: HashMap<String, usize>,
}

impl Named {
    fn new(name: &str, provider: &Arc<str>) -> Self {
        Self {
            name: name.trim().to_owned(),
            provider: provider.clone(),
            pages: HashMap::new(),
            plays: 0,
            time: Duration::ZERO,
            songs: HashMap::new(),
        }
    }

    fn add(&mut self, page: Option<&ItemId>, provider: &Arc<str>, song: &str, time: Duration) {
        self.plays += 1;
        self.time += time;
        *self.songs.entry(song.to_owned()).or_default() += 1;
        if let Some(page) = page {
            *self
                .pages
                .entry((provider.clone(), page.clone()))
                .or_default() += 1;
        }
    }

    /// The artist with the page most of their plays led to and the cover of the song of theirs
    /// played most.
    fn ranked(self, songs: &HashMap<String, Song>) -> Artist {
        let page = self
            .pages
            .into_iter()
            .max_by(|(a, x), (b, y)| x.cmp(y).then_with(|| b.0.cmp(&a.0)))
            .map(|(page, _)| page);
        let (provider, id) = match page {
            Some((provider, id)) => (provider, Some(id)),
            None => (self.provider, None),
        };
        let mut favourites: Vec<(&String, &usize)> = self.songs.iter().collect();
        favourites.sort_by(|(a, x), (b, y)| y.cmp(x).then_with(|| a.cmp(b)));
        let cover = favourites
            .iter()
            .find_map(|(song, _)| songs.get(*song)?.track.cover.clone());
        Artist {
            name: self.name,
            id,
            provider,
            plays: self.plays,
            time: self.time,
            songs: self.songs.len(),
            cover,
        }
    }
}

/// The `limit` first places of `entries`: most plays first, then most time, then by name.
fn top<T>(
    mut entries: Vec<T>,
    limit: usize,
    rank: impl Fn(&T) -> (usize, Duration, String),
) -> Vec<T> {
    entries.sort_by_cached_key(|entry| {
        let (plays, time, name) = rank(entry);
        (Reverse(plays), Reverse(time), name)
    });
    entries.truncate(limit);
    entries
}

fn busiest(days: &BTreeMap<Date, Today>, songs: &HashMap<String, Song>) -> Option<Busiest> {
    let (date, today) = days
        .iter()
        .filter(|(_, today)| today.plays > 0)
        .max_by_key(|(date, today)| (today.time, today.plays, Reverse(**date)))?;
    let song = most(&today.songs)
        .filter(|(_, plays)| *plays > 1)
        .and_then(|(song, _)| Some(songs.get(song)?.track.clone()));
    Some(Busiest {
        day: Day {
            date: *date,
            plays: today.plays,
            time: today.time,
        },
        song,
    })
}

fn repeated(days: &BTreeMap<Date, Today>, songs: &HashMap<String, Song>) -> Option<Repeated> {
    days.iter()
        .filter_map(|(date, today)| {
            let (song, plays) = most(&today.songs)?;
            Some((date, song, plays))
        })
        .max_by_key(|(date, _, plays)| (*plays, Reverse(**date)))
        .filter(|(_, _, plays)| *plays >= REPEATS)
        .and_then(|(date, song, plays)| {
            Some(Repeated {
                track: songs.get(song)?.track.clone(),
                date: *date,
                plays,
            })
        })
}

/// The key counted most, the first by name among equals.
fn most(counts: &HashMap<String, usize>) -> Option<(&String, usize)> {
    counts
        .iter()
        .max_by(|(a, x), (b, y)| x.cmp(y).then_with(|| b.cmp(a)))
        .map(|(key, count)| (key, *count))
}

fn streak(days: &BTreeMap<Date, Today>) -> Option<Streak> {
    let mut best: Option<Streak> = None;
    let mut run: Option<Streak> = None;
    for date in days
        .iter()
        .filter(|(_, today)| today.plays > 0)
        .map(|(date, _)| *date)
    {
        let next = match run {
            Some(held) if held.last.tomorrow().is_ok_and(|next| next == date) => Streak {
                last: date,
                days: held.days + 1,
                ..held
            },
            _ => Streak {
                first: date,
                last: date,
                days: 1,
            },
        };
        run = Some(next);
        if best.is_none_or(|best| next.days > best.days) {
            best = Some(next);
        }
    }
    best.filter(|best| best.days >= STREAK)
}

/// The genres named most with their share of the listens that name any, or nothing while too few
/// listens do.
fn shares(genres: HashMap<String, Genre>, tagged: usize, plays: usize) -> Vec<Genre> {
    if plays == 0 || (tagged as f32) < plays as f32 * GENRES_KNOWN {
        return Vec::new();
    }
    let mut genres = top(genres.into_values().collect(), GENRES, |genre| {
        (genre.plays, Duration::ZERO, genre.name.clone())
    });
    for genre in &mut genres {
        genre.share = genre.plays as f32 / tagged as f32;
    }
    genres
}

/// The day and the hour a moment falls in for the listener.
fn local(at: i64, zone: &TimeZone) -> (Date, usize) {
    let stamp = Timestamp::from_millisecond(at).unwrap_or(Timestamp::UNIX_EPOCH);
    let there = stamp.to_zoned_datetime(zone.clone());
    (there.date(), usize::from(there.hour().unsigned_abs()))
}

fn midnight(day: Date, zone: &TimeZone) -> i64 {
    day.to_zoned_datetime(zone.clone())
        .map_or(0, |there| there.timestamp().as_millisecond())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone() -> TimeZone {
        TimeZone::get("Europe/Berlin").unwrap()
    }

    fn at(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> i64 {
        date(year, month, day)
            .at(hour, minute, 0, 0)
            .to_zoned_datetime(zone())
            .unwrap()
            .timestamp()
            .as_millisecond()
    }

    fn play(name: &str, artist: &str, at: i64) -> Play {
        Play {
            track: Track {
                name: name.to_owned(),
                artists: Arc::from(artist),
                duration: Duration::from_secs(200),
                ..Track::default()
            },
            provider: Arc::from("local"),
            at,
            heard: Some(Duration::from_secs(200)),
        }
    }

    fn recap(period: Period, plays: Vec<Play>) -> Recap {
        let since = plays.iter().map(|play| play.at).min();
        Recap::of(period, plays, &HashSet::new(), since, &zone())
    }

    #[test]
    fn a_period_ends_where_the_next_begins_in_local_time() {
        let year = Period::Year(2026);
        assert!(year.contains(date(2026, 12, 31)));
        assert!(!year.contains(date(2027, 1, 1)));
        assert_eq!(year.span(&zone()).0, at(2026, 1, 1, 0, 0));
        assert_eq!(
            Period::Month(2026, 12).span(&zone()).1,
            at(2027, 1, 1, 0, 0)
        );
        // half an hour before the new year in Berlin is still the old year there
        let played = recap(year, vec![play("a", "x", at(2025, 12, 31, 23, 30))]);
        assert_eq!(played.plays, 0);
    }

    #[test]
    fn an_untimed_listen_lasts_until_the_next_one() {
        let mut first = play("a", "x", at(2026, 3, 1, 10, 0));
        first.heard = None;
        let mut skipped = play("b", "x", at(2026, 3, 1, 10, 10));
        skipped.heard = None;
        let last = play("c", "x", skipped.at + 5_000);
        let recap = recap(Period::Year(2026), vec![last, skipped, first]);
        assert_eq!(recap.time, Duration::from_secs(200 + 5 + 200));
        assert_eq!(recap.plays, 2, "five seconds of a song are a skip");
        assert!(!recap.timed);
        assert_eq!(recap.song_count, 2);
    }

    #[test]
    fn a_short_song_counts_once_half_of_it_played() {
        let mut jingle = play("jingle", "x", at(2026, 3, 1, 10, 0));
        jingle.track.duration = Duration::from_secs(20);
        jingle.heard = Some(Duration::from_secs(12));
        assert_eq!(recap(Period::Year(2026), vec![jingle.clone()]).plays, 1);
        jingle.heard = Some(Duration::from_secs(4));
        assert_eq!(recap(Period::Year(2026), vec![jingle]).plays, 0);
    }

    #[test]
    fn the_same_song_from_two_providers_is_one() {
        let mut other = play("Song ", "ARTIST", at(2026, 3, 2, 10, 0));
        other.provider = Arc::from("spotify");
        let recap = recap(
            Period::Month(2026, 3),
            vec![play("song", "Artist", at(2026, 3, 1, 10, 0)), other],
        );
        assert_eq!((recap.song_count, recap.songs[0].plays), (1, 2));
        assert_eq!((recap.artist_count, recap.artists[0].plays), (1, 2));
    }

    #[test]
    fn ranks_go_by_plays_then_time_then_name() {
        let mut long = play("long", "z", at(2026, 5, 1, 9, 0));
        long.heard = Some(Duration::from_secs(400));
        let recap = recap(
            Period::Year(2026),
            vec![
                play("b", "x", at(2026, 5, 1, 10, 0)),
                play("a", "y", at(2026, 5, 1, 11, 0)),
                long,
                play("twice", "x", at(2026, 5, 1, 12, 0)),
                play("twice", "x", at(2026, 5, 1, 13, 0)),
            ],
        );
        let names: Vec<_> = recap
            .songs
            .iter()
            .map(|song| song.track.name.as_str())
            .collect();
        assert_eq!(names, ["twice", "long", "a", "b"]);
        assert_eq!(recap.artists[0].name, "x");
        assert_eq!(recap.artists[0].songs, 2);
    }

    #[test]
    fn streaks_run_across_months_and_need_three_days() {
        let days = [(1, 30), (1, 31), (2, 1), (2, 2), (2, 10), (2, 11)];
        let plays = days
            .iter()
            .map(|(month, day)| play("a", "x", at(2026, *month, *day, 12, 0)))
            .collect();
        let streak = recap(Period::Year(2026), plays).streak.unwrap();
        assert_eq!(
            streak,
            Streak {
                first: date(2026, 1, 30),
                last: date(2026, 2, 2),
                days: 4
            }
        );
        let two = vec![
            play("a", "x", at(2026, 1, 1, 12, 0)),
            play("a", "x", at(2026, 1, 2, 12, 0)),
        ];
        assert_eq!(recap(Period::Year(2026), two).streak, None);
    }

    #[test]
    fn the_busiest_day_and_the_song_on_repeat_are_found() {
        let mut plays: Vec<Play> = (0..4)
            .map(|minute| play("loop", "x", at(2026, 6, 5, 20, minute * 5)))
            .collect();
        plays.push(play("other", "y", at(2026, 6, 6, 9, 0)));
        plays.push(play("other", "y", at(2026, 6, 6, 9, 10)));
        let recap = recap(Period::Year(2026), plays);
        let busiest = recap.busiest.as_ref().unwrap();
        assert_eq!(busiest.day.date, date(2026, 6, 5));
        assert_eq!(busiest.song.as_ref().unwrap().name, "loop");
        let repeated = recap.repeated.as_ref().unwrap();
        assert_eq!((repeated.plays, repeated.date), (4, date(2026, 6, 5)));
        assert_eq!(recap.favourite_hour(), Some(20));
        assert_eq!(
            recap.parts().map(|part| (part * 6.).round()),
            [2., 0., 4., 0.]
        );
        let june = recap.months[5].song.as_ref().unwrap();
        assert_eq!(june.name, "loop");
        assert!(recap.months[6].song.is_none());
        assert_eq!(recap.first.as_ref().unwrap().1, date(2026, 6, 5));
    }

    #[test]
    fn a_name_is_new_only_once_the_history_has_settled() {
        let plays = vec![
            play("a", "first weeks", at(2026, 2, 1, 12, 0)),
            play("b", "known", at(2026, 4, 1, 12, 0)),
            play("c", "new", at(2026, 4, 2, 12, 0)),
            play("d", "first weeks", at(2026, 4, 3, 12, 0)),
        ];
        let earlier = HashSet::from([artist_key("Known")]);
        let since = Some(at(2026, 1, 20, 0, 0));
        let recap = Recap::of(Period::Year(2026), plays, &earlier, since, &zone());
        let new = recap.discoveries.unwrap();
        assert_eq!((new.count, new.artists[0].name.as_str()), (1, "new"));
    }

    #[test]
    fn genres_speak_only_when_enough_songs_name_one() {
        let named = |genre: &str, minute| {
            let mut play = play(genre, "x", at(2026, 7, 1, 12, minute));
            play.track.genres = vec![genre.to_owned(), genre.to_uppercase()];
            play
        };
        let mut plays = vec![named("rock", 0), named("rock", 5), named("jazz", 10)];
        let told = recap(Period::Year(2026), plays.clone());
        assert_eq!(told.genres[0].name, "rock");
        assert!((told.genres[0].share - 2. / 3.).abs() < 1e-3);
        plays.extend((0..20).map(|index| play("plain", "x", at(2026, 7, 2, 12, index))));
        assert!(recap(Period::Year(2026), plays).genres.is_empty());
    }

    #[test]
    fn an_album_takes_more_than_one_song() {
        let on = |name: &str, album: &str, hour| {
            let mut play = play(name, "x", at(2026, 7, 1, hour, 0));
            play.track.album = Arc::from(album);
            play
        };
        let recap = recap(
            Period::Year(2026),
            vec![
                on("a", "whole", 8),
                on("b", "whole", 9),
                on("single", "single", 10),
                on("single", "single", 11),
                on("single", "single", 12),
            ],
        );
        assert_eq!(recap.albums.len(), 1);
        assert_eq!(
            (&*recap.albums[0].name, recap.albums[0].songs),
            ("whole", 2)
        );
    }

    #[test]
    fn depth_follows_how_much_was_played() {
        let year = Period::Year(2026);
        let many = |count: usize, songs: usize| {
            let plays = (0..count)
                .map(|index| {
                    let day = 1 + (index % 28) as i8;
                    let name = format!("song {}", index % songs);
                    play(&name, "x", at(2026, 1 + (index / 28) as i8, day, 12, 0))
                })
                .collect();
            recap(year, plays).depth()
        };
        assert_eq!(recap(year, Vec::new()).depth(), Depth::Empty);
        assert_eq!(many(9, 9), Depth::Empty);
        assert_eq!(many(30, 20), Depth::Short);
        assert_eq!(many(100, 3), Depth::Short);
        assert_eq!(many(100, 30), Depth::Full);
    }

    #[test]
    fn periods_come_newest_first_with_the_year_above_its_months() {
        let plays = [
            at(2025, 12, 31, 23, 59),
            at(2026, 3, 1, 12, 0),
            at(2026, 11, 1, 12, 0),
        ];
        assert_eq!(
            periods(plays, &zone()),
            [
                Period::Year(2026),
                Period::Month(2026, 11),
                Period::Month(2026, 3),
                Period::Year(2025),
                Period::Month(2025, 12),
            ]
        );
    }

    #[test]
    fn a_year_is_offered_around_its_end() {
        assert_eq!(season(date(2026, 12, 1)), Some(2026));
        assert_eq!(season(date(2027, 1, 31)), Some(2026));
        assert_eq!(season(date(2027, 2, 1)), None);
    }
}
