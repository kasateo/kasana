//! What the page is told, in the shape it reads.

use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

/// How the page is laid out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    /// The cover beside the title, the artist and the progress.
    #[default]
    Card,
    /// A slim strip across the bottom of the picture.
    Strip,
    /// A large cover with the words under it.
    Cover,
    /// The words alone.
    Words,
    /// The lyrics, large, sung word by word.
    Karaoke,
}

impl Style {
    pub const ALL: [Self; 5] = [
        Self::Card,
        Self::Strip,
        Self::Cover,
        Self::Words,
        Self::Karaoke,
    ];

    /// The size of a browser source the layout fills to the edge, in pixels. `lyrics` tells
    /// whether a line of them is shown besides.
    pub fn size(self, art: Art, lyrics: bool) -> (u32, u32) {
        match (self, lyrics) {
            (Self::Card, false) => (560, 144),
            (Self::Card, true) => (560, 204),
            (Self::Strip, _) => (1280, 84),
            (Self::Cover, false) if art == Art::None => (360, 116),
            (Self::Cover, true) if art == Art::None => (360, 176),
            (Self::Cover, false) => (360, 476),
            (Self::Cover, true) => (360, 536),
            (Self::Words, false) => (640, 132),
            (Self::Words, true) => (640, 196),
            (Self::Karaoke, _) => (1280, 360),
        }
    }
}

/// What the words stand on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Panel {
    #[default]
    Dark,
    Light,
    /// A dark shade of the cover's strongest colour.
    Cover,
    /// Nothing, with an outline around the letters so they read over any picture.
    Clear,
}

impl Panel {
    pub const ALL: [Self; 4] = [Self::Dark, Self::Light, Self::Cover, Self::Clear];
}

/// The side of the source the page keeps to when the source is larger than it needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

impl Align {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];
}

/// The height of the source the page keeps to when the source is taller than it needs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Vertical {
    Top,
    Middle,
    #[default]
    Bottom,
}

impl Vertical {
    pub const ALL: [Self; 3] = [Self::Top, Self::Middle, Self::Bottom];
}

/// How the cover sits in the layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Art {
    /// Inside the padding, as far from every edge.
    #[default]
    Inset,
    /// Up to the very edge.
    Edge,
    /// A circle.
    Round,
    /// Left out, the words taking its place.
    None,
}

impl Art {
    pub const ALL: [Self; 4] = [Self::Inset, Self::Edge, Self::Round, Self::None];
}

/// The typeface of the words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Face {
    #[default]
    Inter,
    Condensed,
    Serif,
    Mono,
}

impl Face {
    pub const ALL: [Self; 4] = [Self::Inter, Self::Condensed, Self::Serif, Self::Mono];
}

/// Writes a choice by its id. Reading one takes an id it does not know for the default, so a
/// mistyped one never loses the settings around it.
macro_rules! named {
    ($choice:ty, $($variant:ident => $id:literal),+) => {
        impl $choice {
            /// The id settings and pages know the choice by.
            pub fn id(self) -> &'static str {
                match self {
                    $(Self::$variant => $id),+
                }
            }
        }

        impl Serialize for $choice {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(self.id())
            }
        }

        impl<'de> Deserialize<'de> for $choice {
            fn deserialize<D: serde::Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
                let id = String::deserialize(from)?;
                let known = Self::ALL.into_iter().find(|choice| choice.id() == id);
                Ok(known.unwrap_or_default())
            }
        }
    };
}

named!(Style, Card => "card", Strip => "strip", Cover => "cover", Words => "words", Karaoke => "karaoke");
named!(Panel, Dark => "dark", Light => "light", Cover => "cover", Clear => "clear");
named!(Vertical, Top => "top", Middle => "middle", Bottom => "bottom");
named!(Art, Inset => "inset", Edge => "edge", Round => "round", None => "none");
named!(Face, Inter => "inter", Condensed => "condensed", Serif => "serif", Mono => "mono");
named!(Align, Left => "left", Center => "center", Right => "right");

/// The colour of the progress and of the words being sung.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accent {
    /// The strongest colour of the cover.
    #[default]
    Cover,
    /// One colour for every song, as red, green and blue.
    Fixed(u32),
}

impl Accent {
    const COVER: &'static str = "cover";

    /// The accent the way settings and pages write it: `cover` or `#rrggbb`.
    pub fn written(self) -> String {
        match self {
            Self::Cover => Self::COVER.to_owned(),
            Self::Fixed(color) => format!("#{:06x}", color & 0xFF_FF_FF),
        }
    }

    pub fn read(text: &str) -> Option<Self> {
        if text == Self::COVER {
            return Some(Self::Cover);
        }
        let digits = text.strip_prefix('#').filter(|digits| digits.len() == 6)?;
        u32::from_str_radix(digits, 16).ok().map(Self::Fixed)
    }
}

impl Serialize for Accent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.written())
    }
}

/// Anything unknown is taken for the cover's colour, so a mistyped one never loses the settings.
impl<'de> Deserialize<'de> for Accent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Ok(Self::read(&text).unwrap_or_default())
    }
}

/// How the page looks and what it leaves out.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Look {
    pub style: Style,
    pub panel: Panel,
    pub align: Align,
    pub vertical: Vertical,
    pub accent: Accent,
    pub cover: Art,
    pub font: Face,
    /// How round the corners are, in units of the layout.
    pub radius: u8,
    /// How solid the ground is, in percent.
    pub opacity: u8,
    /// How large the words are against their usual size, in percent.
    pub text: u8,
    /// Whether the cover stands on the right.
    pub mirror: bool,
    pub artist: bool,
    pub progress: bool,
    /// Whether the time played and the length stand beside the progress.
    pub times: bool,
    /// Whether a thin line goes around the box.
    pub border: bool,
    /// Whether anything slides. Without it a long name ends in an ellipsis.
    pub motion: bool,
    /// Whether a line of lyrics is shown besides the song. The karaoke shows them anyway.
    pub lyrics: bool,
    /// How each letter moves as it is sung, or `None` for words that only rise and fill.
    pub pop: Option<Pop>,
    /// What moves behind the words with the sound, if anything does.
    pub visual: Option<Visual>,
    /// Whether the page empties while the song is paused.
    pub hides: bool,
    /// The language of the listener, for the page.
    pub language: String,
    /// What the preview says while nothing plays, in that language.
    pub idle: String,
}

/// The visualizer behind the words.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Visual {
    /// The id the app knows the style by.
    pub style: &'static str,
    /// How far each knob of it is turned, in percent.
    pub knobs: BTreeMap<&'static str, u16>,
}

/// The way a letter moves as it is sung.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pop {
    /// How long one letter takes, in milliseconds.
    pub length: f32,
    /// Whether the keyframes are joined by an ease rather than straight lines.
    pub smooth: bool,
    /// The progress, the height above the line in ems, the scale and the glow of each keyframe.
    pub keys: Vec<(f32, f32, f32, f32)>,
}

/// The song on show.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Song {
    pub title: String,
    pub artist: String,
    /// How long it is in milliseconds, 0 for something without an end.
    pub length: u64,
}

/// One line of the lyrics. Its times are in milliseconds.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Line {
    pub start: u64,
    pub end: Option<u64>,
    pub text: String,
    /// When every word is sung, empty when only the line is timed.
    pub words: Vec<Word>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Word {
    pub start: u64,
    pub end: u64,
    pub text: String,
}

/// `value` as one line of JSON.
pub(crate) fn written(value: &impl Serialize) -> Arc<str> {
    match serde_json::to_string(value) {
        Ok(text) => text.into(),
        Err(error) => {
            log::warn!("broadcast: cannot write an event: {error}");
            "null".into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_choice_reads_back_and_an_unknown_one_is_the_default() {
        for style in Style::ALL {
            let text = serde_json::to_string(&style).unwrap();
            assert_eq!(serde_json::from_str::<Style>(&text).unwrap(), style);
        }
        assert_eq!(
            serde_json::from_str::<Panel>("\"glass\"").unwrap(),
            Panel::Dark
        );
    }

    #[test]
    fn an_accent_reads_back_what_it_writes_and_ignores_the_rest() {
        for accent in [Accent::Cover, Accent::Fixed(0x00_ff_7a), Accent::Fixed(0)] {
            assert_eq!(Accent::read(&accent.written()), Some(accent));
        }
        for wrong in ["", "red", "#fff", "#12345g", "#1234567"] {
            assert_eq!(Accent::read(wrong), None);
        }
    }
}
