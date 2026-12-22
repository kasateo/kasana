//! Listening stats worked out from the plays the history holds: how much was played, and the
//! artists and songs that came up most. Added in this fork.

use std::collections::HashMap;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{AnyElement, div};
use i18n::t;
use music::Track;
use ui::{ActiveTheme as _, Label, Text, runtime};

/// How many names each top list shows.
const TOP: usize = 5;

/// What a list of plays adds up to.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Stats {
    pub plays: usize,
    pub songs: usize,
    pub artists: usize,
    pub time: Duration,
    /// The artists played most, with their plays, most first.
    pub top_artists: Vec<(String, usize)>,
    /// The songs played most, as "title - artists" with their plays, most first.
    pub top_songs: Vec<(String, usize)>,
}

impl Stats {
    /// The stats of `plays`, one track per play. Ties keep the name that comes first.
    pub fn of(plays: &[Track]) -> Self {
        let mut songs: HashMap<String, (String, usize)> = HashMap::new();
        let mut artists: HashMap<&str, usize> = HashMap::new();
        let mut time = Duration::ZERO;
        for play in plays {
            time += play.duration;
            let key = match &play.id {
                Some(id) => id.to_string(),
                None => format!("{}\u{0}{}", play.name, play.artists),
            };
            songs
                .entry(key)
                .or_insert_with(|| (format!("{} - {}", play.name, play.artists), 0))
                .1 += 1;
            if !play.artists.is_empty() {
                *artists.entry(&play.artists).or_default() += 1;
            }
        }
        Self {
            plays: plays.len(),
            songs: songs.len(),
            artists: artists.len(),
            time,
            top_artists: top(artists.into_iter().map(|(name, count)| (name.to_owned(), count))),
            top_songs: top(songs.into_values()),
        }
    }
}

/// The `TOP` entries with the most plays, most first and alphabetical among equals.
fn top(entries: impl Iterator<Item = (String, usize)>) -> Vec<(String, usize)> {
    let mut entries: Vec<_> = entries.collect();
    entries.sort_by(|(a, x), (b, y)| y.cmp(x).then_with(|| a.cmp(b)));
    entries.truncate(TOP);
    entries
}

/// The stats as the body of a dialog: the totals, then the two top lists.
pub(crate) fn body(stats: &Stats, cx: &gpui::App) -> AnyElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    let total = |text: gpui::SharedString| {
        div()
            .text_size(theme.text(Text::Small))
            .text_color(muted)
            .child(text)
    };
    let list = |title: gpui::SharedString, entries: &[(String, usize)]| {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(Label::new(title).eyebrow())
            .children(entries.iter().map(|(name, plays)| {
                div()
                    .flex()
                    .justify_between()
                    .gap_3()
                    .child(div().min_w_0().truncate().child(name.clone()))
                    .child(
                        div()
                            .flex_none()
                            .text_color(muted)
                            .child(t!("stats-plays", count = *plays)),
                    )
            }))
    };

    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(total(t!(
            "stats-totals",
            plays = stats.plays,
            songs = stats.songs,
            artists = stats.artists
        )))
        .child(total(t!("stats-time", time = runtime(stats.time).to_string())))
        .when(!stats.top_artists.is_empty(), |this| {
            this.child(list(t!("stats-top-artists"), &stats.top_artists))
        })
        .when(!stats.top_songs.is_empty(), |this| {
            this.child(list(t!("stats-top-songs"), &stats.top_songs))
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_played_adds_up_to_nothing() {
        assert_eq!(Stats::of(&[]), Stats::default());
    }

    #[test]
    fn top_lists_rank_by_plays_then_name() {
        let ranked = top(
            [("b".to_owned(), 2), ("a".to_owned(), 2), ("c".to_owned(), 5)].into_iter(),
        );
        let names: Vec<_> = ranked.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names, ["c", "a", "b"]);
    }
}
