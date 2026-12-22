//! Reads the play log for what is worked out from it, such as the recap of a year and the smart
//! mixes. It takes in the plays of every account, since they were all made on this computer.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context as _, Result};
use logic::recap::{Play, artist_key};
use music::{ArtistRef, ItemId, Track, TrackId};
use rusqlite::params;
use storage::Database;

/// The play log, read only.
#[derive(Clone)]
pub(crate) struct PlayLog {
    database: Database,
}

impl PlayLog {
    pub(crate) fn new(database: Database) -> Self {
        Self { database }
    }

    /// When every play the log holds began, in Unix milliseconds, the oldest first.
    pub(crate) fn times(&self) -> Result<Vec<i64>> {
        let connection = self.database.open()?;
        let mut query = connection
            .prepare("SELECT played_at FROM plays ORDER BY played_at")
            .context("cannot prepare a read of when plays were made")?;
        query
            .query_map([], |row| row.get(0))
            .context("cannot read when plays were made")?
            .collect::<rusqlite::Result<_>>()
            .context("cannot decode when plays were made")
    }

    /// The plays that began from `from` until before `to`, the oldest first.
    pub(crate) fn between(&self, from: i64, to: i64) -> Result<Vec<Play>> {
        let connection = self.database.open()?;
        let mut query = connection
            .prepare(
                "SELECT track_id, played_at, name, playable, artists, artist_refs, album,
                        album_id, cover, duration_ms, explicit, heard_ms, genres, provider
                 FROM plays
                 WHERE played_at >= ? AND played_at < ?
                 ORDER BY played_at",
            )
            .context("cannot prepare a read of plays")?;
        let mut shared = Shared::default();
        let rows = query
            .query_map(params![from, to], |row| {
                let refs = row.get_ref(5)?.as_str()?;
                let artist_refs: Vec<ArtistRef> = serde_json::from_str(refs).unwrap_or_default();
                let genres = row
                    .get_ref(12)?
                    .as_str_or_null()?
                    .and_then(|genres| serde_json::from_str(genres).ok())
                    .unwrap_or_default();
                let at: i64 = row.get(1)?;
                let length: i64 = row.get(9)?;
                let heard: Option<i64> = row.get(11)?;
                let provider = shared.text(row.get_ref(13)?.as_str()?);
                let track = Track {
                    id: Some(TrackId::from(row.get_ref(0)?.as_str()?)),
                    name: row.get(2)?,
                    playable: row.get(3)?,
                    artists: shared.text(row.get_ref(4)?.as_str()?),
                    artist_refs: Arc::from(artist_refs),
                    album: shared.text(row.get_ref(6)?.as_str()?),
                    album_id: row.get::<_, Option<String>>(7)?.map(|id| ItemId::read(&id)),
                    cover: row
                        .get_ref(8)?
                        .as_str_or_null()?
                        .map(|cover| shared.text(cover)),
                    duration: span(length),
                    added_at: Some(at / 1_000),
                    explicit: row.get(10)?,
                    genres,
                    ..Track::default()
                };
                Ok(Play {
                    track,
                    provider,
                    at,
                    heard: heard.map(span),
                })
            })
            .context("cannot read plays")?;
        rows.collect::<rusqlite::Result<_>>()
            .context("cannot decode plays")
    }

    /// The artists of every play from before `at`, as [`artist_key`] spells them.
    pub(crate) fn artists_before(&self, at: i64) -> Result<HashSet<String>> {
        let connection = self.database.open()?;
        let mut query = connection
            .prepare("SELECT DISTINCT artists, artist_refs FROM plays WHERE played_at < ?")
            .context("cannot prepare a read of earlier artists")?;
        let mut names = HashSet::new();
        let mut rows = query
            .query(params![at])
            .context("cannot read earlier artists")?;
        while let Some(row) = rows.next().context("cannot read earlier artists")? {
            let refs = row
                .get_ref(1)?
                .as_str()
                .ok()
                .and_then(|refs| serde_json::from_str::<Vec<ArtistRef>>(refs).ok())
                .unwrap_or_default();
            match refs.is_empty() {
                true => _ = names.insert(artist_key(row.get_ref(0)?.as_str().unwrap_or_default())),
                false => names.extend(refs.iter().map(|artist| artist_key(&artist.name))),
            }
        }
        Ok(names)
    }
}

/// The texts read so far, so plays of one album share one copy of its name and cover.
#[derive(Default)]
struct Shared(HashSet<Arc<str>>);

impl Shared {
    fn text(&mut self, text: &str) -> Arc<str> {
        if let Some(held) = self.0.get(text) {
            return held.clone();
        }
        let held: Arc<str> = Arc::from(text);
        self.0.insert(held.clone());
        held
    }
}

fn span(millis: i64) -> Duration {
    Duration::from_millis(millis.max(0).unsigned_abs())
}
