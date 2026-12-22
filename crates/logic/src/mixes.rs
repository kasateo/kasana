//! Mixes made from the listening history alone: what is on repeat, what was loved and left, what
//! belongs to the morning or the night, and the songs barely heard by artists played a lot.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use music::Track;

use crate::recap::{Play, artist_key, credits, song_key};

/// The most songs a mix holds, and the fewest it is worth making of.
const MOST: usize = 40;
const FEWEST: usize = 8;
/// How many times longer the list is that a mix picks its songs from, so a new pick differs.
const POOL: usize = 2;
const DAY: i64 = 24 * 60 * 60 * 1000;

/// What is on repeat: the plays of this many days, each worth half of one this many days later.
const REPEAT_DAYS: i64 = 30;
const REPEAT_HALF: f64 = 10.;
const REPEAT_PLAYS: usize = 3;
/// A forgotten favourite was played this often and not for this many days.
const LOVED: usize = 4;
const LEFT_DAYS: i64 = 60;
/// The hours of the morning and the night, the last ones left out.
const MORNING: [i8; 6] = [5, 6, 7, 8, 9, 10];
const NIGHT: [i8; 6] = [22, 23, 0, 1, 2, 3];
/// How much more often than usual a song is played in those hours to belong there.
const LEANING: f64 = 1.35;
/// How many artists the deep cuts come from, how many songs of each, and how rarely a song of
/// theirs was played to be one.
const LIKED: usize = 20;
const LIKED_PLAYS: usize = 5;
const CUTS_EACH: usize = 4;
const RARE: usize = 2;
/// The most songs one artist has in the other mixes, so none turns into an album.
const EACH: usize = 6;

/// Which mix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    OnRepeat,
    Forgotten,
    DeepCuts,
    Morning,
    Night,
}

impl Kind {
    pub const ALL: [Self; 5] = [
        Self::OnRepeat,
        Self::Forgotten,
        Self::DeepCuts,
        Self::Morning,
        Self::Night,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::OnRepeat => "on-repeat",
            Self::Forgotten => "forgotten",
            Self::DeepCuts => "deep-cuts",
            Self::Morning => "morning",
            Self::Night => "night",
        }
    }
}

/// A song with the provider it is played from.
#[derive(Clone, Debug, PartialEq)]
pub struct Pick {
    pub track: Track,
    pub provider: Arc<str>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mix {
    pub kind: Kind,
    pub songs: Vec<Pick>,
}

/// One song with everything known of its plays.
struct Known {
    pick: Pick,
    plays: usize,
    /// The plays of the last weeks, the older the less each is worth.
    recent: f64,
    lately: usize,
    last: i64,
    morning: usize,
    night: usize,
}

/// The mixes the plays give, those with too few songs left out. `library` holds songs that may
/// never have been played, `now` is in Unix milliseconds, and another `seed` picks other songs.
pub fn mixes(plays: &[Play], library: &[Pick], now: i64, seed: u64, zone: &TimeZone) -> Vec<Mix> {
    let songs = count(plays, now, zone);
    let whole = plays.len().max(1) as f64;
    let mornings = songs.values().map(|song| song.morning).sum::<usize>() as f64 / whole;
    let nights = songs.values().map(|song| song.night).sum::<usize>() as f64 / whole;
    Kind::ALL
        .into_iter()
        .filter_map(|kind| {
            let salt = seed.wrapping_mul(31).wrapping_add(kind as u64);
            let songs = match kind {
                Kind::OnRepeat => ranked(&songs, |song| {
                    (song.lately >= REPEAT_PLAYS).then_some(song.recent)
                }),
                Kind::Forgotten => ranked(&songs, |song| {
                    let left = now - song.last > LEFT_DAYS * DAY;
                    (left && song.plays >= LOVED).then_some(song.plays as f64)
                }),
                Kind::Morning => ranked(&songs, |song| leaning(song.morning, song.plays, mornings)),
                Kind::Night => ranked(&songs, |song| leaning(song.night, song.plays, nights)),
                Kind::DeepCuts => cuts(&songs, library, salt),
            };
            let songs = match kind {
                // what is on repeat is a fact, so it stays in its order
                Kind::OnRepeat => spread(songs, EACH, MOST),
                Kind::DeepCuts => songs,
                _ => shuffled(spread(songs, EACH, MOST * POOL), salt, MOST),
            };
            (songs.len() >= FEWEST).then_some(Mix { kind, songs })
        })
        .collect()
}

fn count(plays: &[Play], now: i64, zone: &TimeZone) -> HashMap<String, Known> {
    let mut songs: HashMap<String, Known> = HashMap::new();
    for play in plays {
        let known = songs.entry(song_key(&play.track)).or_insert_with(|| Known {
            pick: Pick {
                track: play.track.clone(),
                provider: play.provider.clone(),
            },
            plays: 0,
            recent: 0.,
            lately: 0,
            last: play.at,
            morning: 0,
            night: 0,
        });
        known.plays += 1;
        // the latest play names the copy to play, whose service is the likeliest still in use
        if play.at >= known.last {
            known.last = play.at;
            known.pick = Pick {
                track: play.track.clone(),
                provider: play.provider.clone(),
            };
        }
        let age = (now - play.at).max(0);
        if age <= REPEAT_DAYS * DAY {
            known.lately += 1;
            known.recent += 0.5_f64.powf(age as f64 / DAY as f64 / REPEAT_HALF);
        }
        let hour = Timestamp::from_millisecond(play.at)
            .map(|at| at.to_zoned_datetime(zone.clone()).hour())
            .unwrap_or_default();
        known.morning += usize::from(MORNING.contains(&hour));
        known.night += usize::from(NIGHT.contains(&hour));
    }
    songs
}

/// How much a song belongs to hours that hold `usual` of all plays, or `None` when it does not.
fn leaning(inside: usize, plays: usize, usual: f64) -> Option<f64> {
    if inside < 2 || usual <= 0. {
        return None;
    }
    let lean = inside as f64 / plays as f64 / usual;
    (lean >= LEANING).then(|| lean.min(4.) * (inside as f64).sqrt())
}

/// The songs `score` keeps, the best first.
fn ranked(songs: &HashMap<String, Known>, score: impl Fn(&Known) -> Option<f64>) -> Vec<Pick> {
    let mut kept: Vec<(f64, &String, &Known)> = songs
        .iter()
        .filter_map(|(key, song)| Some((score(song)?, key, song)))
        .collect();
    kept.sort_by(|(one, a, _), (other, b, _)| other.total_cmp(one).then_with(|| a.cmp(b)));
    kept.into_iter()
        .map(|(_, _, song)| song.pick.clone())
        .collect()
}

/// The first `most` songs of `songs` with at most `each` of one artist.
fn spread(songs: Vec<Pick>, each: usize, most: usize) -> Vec<Pick> {
    let mut held: HashMap<String, usize> = HashMap::new();
    songs
        .into_iter()
        .filter(|pick| {
            let count = held.entry(lead(&pick.track)).or_default();
            *count += 1;
            *count <= each
        })
        .take(most)
        .collect()
}

/// The artist a song counts towards.
fn lead(track: &Track) -> String {
    credits(track)
        .next()
        .map(|(name, _)| artist_key(name))
        .unwrap_or_default()
}

/// Songs hardly played, by the artists played most, some of them never heard at all.
fn cuts(songs: &HashMap<String, Known>, library: &[Pick], seed: u64) -> Vec<Pick> {
    let mut artists: HashMap<String, usize> = HashMap::new();
    for song in songs.values() {
        *artists.entry(lead(&song.pick.track)).or_default() += song.plays;
    }
    artists.remove("");
    let mut liked: Vec<(String, usize)> = artists
        .into_iter()
        .filter(|(_, plays)| *plays >= LIKED_PLAYS)
        .collect();
    liked.sort_by_key(|(name, plays)| (Reverse(*plays), name.clone()));
    liked.truncate(LIKED);
    let liked: HashSet<String> = liked.into_iter().map(|(name, _)| name).collect();

    let mut seen = HashSet::new();
    let rare = songs
        .values()
        .filter(|song| song.plays <= RARE)
        .map(|song| &song.pick);
    let unheard = library
        .iter()
        .filter(|pick| !songs.contains_key(&song_key(&pick.track)));
    let mut found: Vec<(String, Pick)> = rare
        .chain(unheard)
        .filter(|pick| liked.contains(&lead(&pick.track)))
        .map(|pick| (song_key(&pick.track), pick.clone()))
        .filter(|(key, _)| seen.insert(key.clone()))
        .collect();
    // a map has no order of its own, and the same seed has to give the same songs
    found.sort_by(|(one, _), (other, _)| one.cmp(other));
    let found = found.into_iter().map(|(_, pick)| pick).collect();
    let mixed = shuffled(found, seed, usize::MAX);
    spread(mixed, CUTS_EACH, MOST)
}

/// `most` of `songs` in an order `seed` decides, keeping songs of one artist apart where there
/// are others to put between them.
fn shuffled(mut songs: Vec<Pick>, seed: u64, most: usize) -> Vec<Pick> {
    let mut state = seed ^ 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        // SplitMix64, enough to mix songs and the same on every computer
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    };
    for last in (1..songs.len()).rev() {
        let other = (next() % (last as u64 + 1)) as usize;
        songs.swap(last, other);
    }
    songs.truncate(most);
    for at in 1..songs.len() {
        let before = lead(&songs[at - 1].track);
        if lead(&songs[at].track) != before {
            continue;
        }
        if let Some(step) = songs[at..]
            .iter()
            .position(|pick| lead(&pick.track) != before)
        {
            songs.swap(at, at + step);
        }
    }
    songs
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_766_000_000_000;

    fn pick(name: &str, artist: &str) -> Pick {
        Pick {
            track: Track {
                name: name.to_owned(),
                artists: Arc::from(artist),
                playable: true,
                ..Track::default()
            },
            provider: Arc::from("local"),
        }
    }

    /// A play `days` ago at `hour` UTC.
    fn play(name: &str, artist: &str, days: i64, hour: i64) -> Play {
        let Pick { track, provider } = pick(name, artist);
        let midnight = NOW - NOW.rem_euclid(DAY);
        Play {
            track,
            provider,
            at: midnight - days * DAY + hour * DAY / 24,
            heard: None,
        }
    }

    fn mix(all: &[Mix], kind: Kind) -> Option<Vec<&str>> {
        let mix = all.iter().find(|mix| mix.kind == kind)?;
        Some(mix.songs.iter().map(|pick| &*pick.track.name).collect())
    }

    #[test]
    fn songs_loved_and_left_are_told_from_those_on_repeat() {
        let mut plays = Vec::new();
        for song in 0..10 {
            let (old, new) = (format!("old {song}"), format!("new {song}"));
            for time in 0..5 {
                plays.push(play(&old, &format!("a{song}"), 120 + time, 14));
                plays.push(play(&new, &format!("b{song}"), 1 + time, 14));
            }
        }
        // loved, but heard again yesterday
        plays.extend((0..6).map(|time| play("back", "c", 100 + time, 14)));
        plays.push(play("back", "c", 1, 14));

        let all = mixes(&plays, &[], NOW, 1, &TimeZone::UTC);
        let forgotten = mix(&all, Kind::Forgotten).unwrap();
        assert_eq!(forgotten.len(), 10);
        assert!(forgotten.iter().all(|name| name.starts_with("old")));
        let repeat = mix(&all, Kind::OnRepeat).unwrap();
        assert!(repeat.iter().all(|name| name.starts_with("new")));
    }

    #[test]
    fn the_night_takes_only_songs_that_lean_there() {
        let mut plays = Vec::new();
        for song in 0..12 {
            let (night, day) = (format!("night {song}"), format!("day {song}"));
            for time in 0..3 {
                plays.push(play(&night, &format!("n{song}"), 3 + time, 23));
                plays.push(play(&day, &format!("d{song}"), 3 + time, 15));
            }
        }
        let all = mixes(&plays, &[], NOW, 1, &TimeZone::UTC);
        let night = mix(&all, Kind::Night).unwrap();
        assert_eq!(night.len(), 12);
        assert!(night.iter().all(|name| name.starts_with("night")));
        assert_eq!(mix(&all, Kind::Morning), None);
    }

    #[test]
    fn deep_cuts_are_rare_songs_of_liked_artists_and_change_with_the_seed() {
        let mut plays = Vec::new();
        let mut library = Vec::new();
        for artist in 0..12 {
            let name = format!("artist {artist}");
            plays.extend((0..8).map(|time| play(&format!("hit {artist}"), &name, time, 12)));
            library.extend((0..9).map(|song| pick(&format!("cut {artist}-{song}"), &name)));
        }
        library.extend((0..20).map(|song| pick(&format!("stranger {song}"), "nobody")));

        let first = mixes(&plays, &library, NOW, 1, &TimeZone::UTC);
        let cuts = mix(&first, Kind::DeepCuts).unwrap();
        assert_eq!(cuts.len(), MOST);
        assert!(cuts.iter().all(|name| name.starts_with("cut")));
        let again = mixes(&plays, &library, NOW, 1, &TimeZone::UTC);
        assert_eq!(mix(&again, Kind::DeepCuts).unwrap(), cuts);
        let other = mixes(&plays, &library, NOW, 2, &TimeZone::UTC);
        assert_ne!(mix(&other, Kind::DeepCuts).unwrap(), cuts);
    }

    #[test]
    fn little_history_gives_no_mixes_and_no_song_comes_twice() {
        let few: Vec<Play> = (0..5)
            .map(|song| play(&format!("{song}"), "a", 1, 9))
            .collect();
        assert!(mixes(&few, &[], NOW, 1, &TimeZone::UTC).is_empty());
        assert!(mixes(&[], &[], NOW, 1, &TimeZone::UTC).is_empty());

        let mut plays = Vec::new();
        for song in 0..60 {
            let (name, artist) = (format!("song {song}"), format!("a{}", song % 15));
            plays.extend((0..4).map(|time| play(&name, &artist, time, (time * 6) % 24)));
        }
        for mix in mixes(&plays, &[], NOW, 3, &TimeZone::UTC) {
            let names: HashSet<String> =
                mix.songs.iter().map(|pick| song_key(&pick.track)).collect();
            assert_eq!(names.len(), mix.songs.len());
            assert!(mix.songs.len() <= MOST);
        }
    }
}
