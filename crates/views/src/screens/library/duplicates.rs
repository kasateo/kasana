//! Finds songs the local library holds more than once, by title, artists and length. Added in
//! this fork.

use std::collections::HashMap;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{AnyElement, div};
use i18n::t;
use music::Track;
use ui::{ActiveTheme as _, Label, Text};

/// How many groups the dialog lists before it only counts the rest.
const SHOWN: usize = 20;
/// How far apart two copies' lengths may be and still be the same recording.
const SLACK: Duration = Duration::from_secs(3);

/// Lowercased letters and digits only, so "Song (Live)" and "song live" compare alike.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Groups of songs that look like copies of each other, each sorted by file and holding two or
/// more. The groups come biggest first.
pub(crate) fn find(tracks: &[Track]) -> Vec<Vec<Track>> {
    let mut named: HashMap<(String, String), Vec<&Track>> = HashMap::new();
    for track in tracks {
        let name = plain(&track.name);
        if name.is_empty() || track.id.is_none() {
            continue;
        }
        named
            .entry((name, plain(&track.artists)))
            .or_default()
            .push(track);
    }
    let mut groups = Vec::new();
    for mut same in named.into_values() {
        if same.len() < 2 {
            continue;
        }
        same.sort_by_key(|track| track.duration);
        let mut run: Vec<&Track> = Vec::new();
        for track in same {
            if run
                .last()
                .is_some_and(|last| track.duration.saturating_sub(last.duration) > SLACK)
            {
                groups.push(std::mem::take(&mut run));
            }
            run.push(track);
        }
        groups.push(run);
    }
    let mut groups: Vec<Vec<Track>> = groups
        .into_iter()
        .filter(|run| run.len() > 1)
        .map(|run| {
            let mut run: Vec<Track> = run.into_iter().cloned().collect();
            run.sort_by(|a, b| a.id.cmp(&b.id));
            run
        })
        .collect();
    groups.sort_by(|a, b| {
        b.len()
            .cmp(&a.len())
            .then_with(|| a[0].name.cmp(&b[0].name))
    });
    groups
}

/// The tracks to hide to keep one copy of each group: all but the first of each.
pub(crate) fn extras(groups: &[Vec<Track>]) -> Vec<music::TrackId> {
    groups
        .iter()
        .flat_map(|group| group.iter().skip(1))
        .filter_map(|track| track.id.clone())
        .collect()
}

fn file(track: &Track) -> String {
    match track.id.as_ref().and_then(|id| id.local()) {
        Some(path) => path.display().to_string(),
        None => String::new(),
    }
}

/// The groups as the body of a dialog.
pub(crate) fn body(groups: &[Vec<Track>], cx: &gpui::App) -> AnyElement {
    let theme = cx.theme();
    let muted = theme.muted_foreground;
    if groups.is_empty() {
        return div()
            .text_color(muted)
            .child(t!("duplicates-none"))
            .into_any_element();
    }
    let copies: usize = groups.iter().map(|group| group.len() - 1).sum();
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            div()
                .text_size(theme.text(Text::Small))
                .text_color(muted)
                .child(t!("duplicates-summary", groups = groups.len(), copies = copies)),
        )
        .children(groups.iter().take(SHOWN).map(|group| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(Label::new(format!("{} - {}", group[0].name, group[0].artists)).eyebrow())
                .children(group.iter().map(|track| {
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(theme.text(Text::Small))
                        .text_color(muted)
                        .child(file(track))
                }))
        }))
        .when(groups.len() > SHOWN, |this| {
            this.child(
                div()
                    .text_color(muted)
                    .child(t!("duplicates-more", count = groups.len() - SHOWN)),
            )
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use music::TrackId;

    fn song(path: &str, name: &str, secs: u64) -> Track {
        Track {
            id: Some(TrackId::Local(path.into())),
            name: name.to_owned(),
            artists: "Artist".into(),
            duration: Duration::from_secs(secs),
            ..Default::default()
        }
    }

    #[test]
    fn copies_of_one_recording_group_and_other_lengths_do_not() {
        let groups = find(&[
            song("a.mp3", "Song", 200),
            song("b.flac", "song!", 201),
            song("c.mp3", "Song", 260),
            song("d.mp3", "Other", 100),
        ]);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].len(), 2);
        assert_eq!(extras(&groups).len(), 1);
    }
}
