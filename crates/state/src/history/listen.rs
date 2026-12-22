//! How long the play under way was really heard: pauses, loading and skipping ahead add nothing.

use std::time::{Duration, Instant};

use music::TrackId;

use super::Entry;

/// How much more has to be heard before the log is told again while a track plays.
const SAVE_EVERY: Duration = Duration::from_secs(60);

/// A play while it is timed, with what names its row in the log.
pub(super) struct Listen {
    scope: String,
    provider: String,
    id: TrackId,
    at: i64,
    /// What was heard in the stretches that already ended.
    heard: Duration,
    /// When the stretch under way began, `None` while nothing sounds.
    since: Option<Instant>,
    /// How much of it the log knows.
    saved: Duration,
}

impl Listen {
    pub(super) fn new(scope: String, provider: String, id: TrackId, at: i64) -> Self {
        Self {
            scope,
            provider,
            id,
            at,
            heard: Duration::ZERO,
            since: None,
            saved: Duration::ZERO,
        }
    }

    pub(super) fn id(&self) -> &TrackId {
        &self.id
    }

    /// Opens or closes a stretch as the track starts or stops sounding. Hands back what the log
    /// should be told once enough was heard since the last time, or as the track stops.
    pub(super) fn follow(&mut self, playing: bool) -> Option<Entry> {
        let stopped = self.since.is_some() && !playing;
        match (playing, self.since) {
            (true, None) => self.since = Some(Instant::now()),
            (false, Some(since)) => {
                self.heard += since.elapsed();
                self.since = None;
            }
            _ => {}
        }
        let heard = self.heard();
        let due = heard >= self.saved + SAVE_EVERY || (stopped && heard > self.saved);
        due.then(|| self.entry(heard))
    }

    /// Ends the play and hands back what the log should be told.
    pub(super) fn finish(mut self) -> Entry {
        let heard = self.heard();
        self.entry(heard)
    }

    fn heard(&self) -> Duration {
        self.heard + self.since.map_or(Duration::ZERO, |since| since.elapsed())
    }

    fn entry(&mut self, heard: Duration) -> Entry {
        self.saved = heard;
        Entry::Heard {
            scope: self.scope.clone(),
            provider: self.provider.clone(),
            track_id: self.id.to_string(),
            at: self.at,
            time: heard,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listen() -> Listen {
        Listen::new(
            "local:me".to_owned(),
            "local".to_owned(),
            TrackId::from("song"),
            0,
        )
    }

    fn time(entry: Entry) -> Duration {
        match entry {
            Entry::Heard { time, .. } => time,
            _ => panic!("not a timing"),
        }
    }

    #[test]
    fn only_the_stretches_that_sound_are_heard() {
        let mut listen = listen();
        assert!(listen.follow(false).is_none(), "nothing sounded yet");
        assert!(listen.follow(true).is_none(), "nothing to tell so soon");
        listen.since = Instant::now().checked_sub(Duration::from_secs(20));
        let told = time(listen.follow(false).expect("a pause is told"));
        assert_eq!(told.as_secs(), 20);
        assert!(listen.follow(false).is_none(), "a longer pause adds nothing");
        assert_eq!(time(listen.finish()).as_secs(), 20);
    }

    #[test]
    fn a_long_track_is_told_about_now_and_then() {
        let mut listen = listen();
        listen.follow(true);
        listen.since = Instant::now().checked_sub(Duration::from_secs(61));
        assert_eq!(time(listen.follow(true).unwrap()).as_secs(), 61);
        assert!(listen.follow(true).is_none(), "the next minute has to pass");
    }
}
