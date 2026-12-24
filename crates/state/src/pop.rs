//! The ways a letter pops as it is sung. The app draws them, and the page OBS opens is handed the
//! same keyframes, so both move alike.

use crate::LyricsStyle;

/// How far, relative to the verse size, a letter stands above its line at the top of the bounce
/// pop. The pop is the one of kasateo.cc: it leaps, overshoots down, and settles in a few wobbles.
/// Every pop is measured in this unit, so a pop that leaps higher stays within a few of them.
pub const BOUNCE_LIFT: f32 = 0.17;

/// How a letter pops as it is sung: a leap, and how far each side of it is turned against the leap
/// on its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pop {
    leap: Leap,
    /// By the place of the knob in `LyricsKnob::ALL`, 1 for one left alone.
    turned: [f32; LyricsKnob::ALL.len()],
}

/// Something about the listener's own lyrics style they can turn, in percent of the leap it is
/// built on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LyricsKnob {
    Height,
    Size,
    Glow,
    Speed,
}

impl LyricsKnob {
    pub const ALL: [Self; 4] = [Self::Height, Self::Size, Self::Glow, Self::Speed];

    pub fn id(self) -> &'static str {
        match self {
            Self::Height => "height",
            Self::Size => "size",
            Self::Glow => "glow",
            Self::Speed => "speed",
        }
    }

    /// The localized name. Resolved at render, never stored.
    pub fn label(self) -> gpui::SharedString {
        match self {
            Self::Height => i18n::t!("settings-lyrics-knob-height"),
            Self::Size => i18n::t!("settings-lyrics-knob-size"),
            Self::Glow => i18n::t!("settings-lyrics-knob-glow"),
            Self::Speed => i18n::t!("settings-lyrics-knob-speed"),
        }
    }

    /// The least and the most it turns to. A leap past the most would run into the line above.
    pub fn range(self) -> (u16, u16) {
        match self {
            Self::Speed => (40, 250),
            _ => (0, 200),
        }
    }
}

/// A way to leap. Each is a set of keyframes over its own time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Leap {
    #[default]
    Bounce,
    Ripple,
    Spring,
    Glow,
    Snap,
    Pulse,
    Float,
    Jelly,
    Flash,
    Heartbeat,
    Drop,
}

/// A keyframe of a pop: its progress, how far the letter stands above its line in ems, its scale
/// and its glow.
pub type Key = (f32, f32, f32, f32);

impl Pop {
    /// The pop a lyrics style asks for, or `None` where the letters do not pop. The listener's own
    /// style is built with [`Self::turned`], since what it is made of stands in the settings.
    pub fn of(style: LyricsStyle) -> Option<Self> {
        Leap::of(style).map(|leap| Self {
            leap,
            turned: [1.; LyricsKnob::ALL.len()],
        })
    }

    /// The same leap with every knob turned to what `percent` answers for it.
    pub fn turned(self, percent: impl Fn(LyricsKnob) -> u16) -> Self {
        let turned = LyricsKnob::ALL.map(|knob| {
            let (least, most) = knob.range();
            f32::from(percent(knob).clamp(least, most)) / 100.
        });
        Self { turned, ..self }
    }

    fn share(self, knob: LyricsKnob) -> f32 {
        self.turned[knob as usize]
    }

    /// How long a letter's pop takes, from the moment it is sung.
    pub fn secs(self) -> f32 {
        self.leap.secs() / self.share(LyricsKnob::Speed)
    }

    /// Whether the keyframes are joined by an ease rather than straight lines.
    pub fn smooth(self) -> bool {
        self.leap.smooth()
    }

    /// The keyframes with every knob applied.
    pub fn keys(self) -> Vec<Key> {
        let keys = self.leap.keys().iter();
        keys.map(|(along, lift, scale, glow)| {
            let (lift, scale, glow) = self.stretched((*lift, *scale, *glow));
            (*along, lift, scale, glow)
        })
        .collect()
    }

    fn stretched(self, (lift, scale, glow): (f32, f32, f32)) -> (f32, f32, f32) {
        (
            lift * self.share(LyricsKnob::Height),
            1. + (scale - 1.) * self.share(LyricsKnob::Size),
            (glow * self.share(LyricsKnob::Glow)).min(1.),
        )
    }

    /// How a letter stands `elapsed` seconds into the pop: how far above its line in ems, how
    /// large against its own size and how strongly it glows. The bounce follows the keyframes of
    /// the site's `lypop` one for one, minus the little tilt a letter cannot take here.
    pub fn at(self, elapsed: f32) -> (f32, f32, f32) {
        let progress = (elapsed / self.secs()).clamp(0., 1.);
        for pair in self.leap.keys().windows(2) {
            let (from, to) = (pair[0], pair[1]);
            if progress <= to.0 {
                let along = (progress - from.0) / (to.0 - from.0);
                let along = match self.smooth() {
                    true => (1. - (along * std::f32::consts::PI).cos()) / 2.,
                    false => along,
                };
                let mix = |a: f32, b: f32| a + (b - a) * along;
                return self.stretched((mix(from.1, to.1), mix(from.2, to.2), mix(from.3, to.3)));
            }
        }
        (0., 1., 0.)
    }
}

impl Leap {
    fn of(style: LyricsStyle) -> Option<Self> {
        match style {
            LyricsStyle::AppleMusic | LyricsStyle::Own => None,
            LyricsStyle::Bounce => Some(Self::Bounce),
            LyricsStyle::Ripple => Some(Self::Ripple),
            LyricsStyle::Spring => Some(Self::Spring),
            LyricsStyle::Glow => Some(Self::Glow),
            LyricsStyle::Snap => Some(Self::Snap),
            LyricsStyle::Pulse => Some(Self::Pulse),
            LyricsStyle::Float => Some(Self::Float),
            LyricsStyle::Jelly => Some(Self::Jelly),
            LyricsStyle::Flash => Some(Self::Flash),
            LyricsStyle::Heartbeat => Some(Self::Heartbeat),
            LyricsStyle::Drop => Some(Self::Drop),
        }
    }

    /// How long a letter's pop takes, from the moment it is sung.
    fn secs(self) -> f32 {
        match self {
            Self::Bounce => 0.62,
            Self::Ripple => 0.95,
            Self::Spring => 0.8,
            Self::Glow => 1.1,
            Self::Snap => 0.26,
            Self::Pulse => 0.8,
            Self::Float => 1.4,
            Self::Jelly => 0.9,
            Self::Flash => 0.4,
            Self::Heartbeat => 1.0,
            Self::Drop => 0.75,
        }
    }

    /// Whether the keyframes are joined by an ease rather than straight lines. The bounce keeps
    /// its straight lines, as the site's `lypop` does.
    fn smooth(self) -> bool {
        self != Self::Bounce
    }

    fn keys(self) -> &'static [Key] {
        match self {
            Self::Bounce => &[
                (0.00, -0.02, 0.96, 0.0),
                (0.22, 0.17, 1.16, 0.85),
                (0.44, -0.04, 0.97, 0.6),
                (0.62, 0.045, 1.04, 0.35),
                (0.80, -0.012, 0.995, 0.15),
                (1.00, 0.0, 1.0, 0.0),
            ],
            // a soft hop that eases up and down once, with a hint of light
            Self::Ripple => &[
                (0.00, 0.0, 1.0, 0.0),
                (0.35, 0.11, 1.05, 0.45),
                (0.70, -0.015, 1.0, 0.25),
                (1.00, 0.0, 1.0, 0.0),
            ],
            // a hard leap that rings: up, under, up a little, under a little
            Self::Spring => &[
                (0.00, -0.06, 0.92, 0.0),
                (0.16, 0.2, 1.24, 1.0),
                (0.36, -0.07, 0.95, 0.7),
                (0.56, 0.08, 1.07, 0.4),
                (0.76, -0.025, 0.99, 0.18),
                (1.00, 0.0, 1.0, 0.0),
            ],
            // the letter stays put and lights, swelling a touch at its brightest
            Self::Glow => &[
                (0.00, 0.0, 1.0, 0.0),
                (0.22, 0.0, 1.07, 1.0),
                (0.65, 0.0, 1.02, 0.6),
                (1.00, 0.0, 1.0, 0.0),
            ],
            // a short tick up and back
            Self::Snap => &[
                (0.00, 0.0, 1.0, 0.0),
                (0.35, 0.1, 1.03, 0.0),
                (1.00, 0.0, 1.0, 0.0),
            ],
            // swells in place and lights, no lift
            Self::Pulse => &[
                (0.00, 0.0, 1.0, 0.0),
                (0.3, 0.0, 1.22, 0.9),
                (1.00, 0.0, 1.0, 0.0),
            ],
            // rises slowly, hangs, and sinks back
            Self::Float => &[
                (0.00, 0.0, 1.0, 0.0),
                (0.4, 0.2, 1.03, 0.5),
                (0.6, 0.2, 1.03, 0.5),
                (1.00, 0.0, 1.0, 0.0),
            ],
            // squashed first, stretched tall, then wobbling back to its own shape
            Self::Jelly => &[
                (0.00, 0.0, 0.84, 0.0),
                (0.2, 0.12, 1.26, 0.6),
                (0.42, -0.02, 0.92, 0.4),
                (0.62, 0.04, 1.08, 0.25),
                (0.82, 0.0, 0.98, 0.1),
                (1.00, 0.0, 1.0, 0.0),
            ],
            // a quick burst of light without any motion
            Self::Flash => &[
                (0.00, 0.0, 1.0, 0.0),
                (0.12, 0.0, 1.04, 1.0),
                (1.00, 0.0, 1.0, 0.0),
            ],
            // two beats, the second softer
            Self::Heartbeat => &[
                (0.00, 0.0, 1.0, 0.0),
                (0.14, 0.0, 1.18, 0.9),
                (0.30, 0.0, 1.0, 0.3),
                (0.48, 0.0, 1.12, 0.6),
                (0.7, 0.0, 1.0, 0.15),
                (1.00, 0.0, 1.0, 0.0),
            ],
            // dips under its line, then comes up and settles
            Self::Drop => &[
                (0.00, 0.0, 1.0, 0.0),
                (0.25, -0.1, 0.96, 0.3),
                (0.6, 0.06, 1.05, 0.5),
                (1.00, 0.0, 1.0, 0.0),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_knobs_stretch_a_leap_and_keep_its_ends_at_rest() {
        let plain = Pop::of(LyricsStyle::Spring).unwrap();
        let own = plain.turned(|knob| match knob {
            LyricsKnob::Height => 200,
            LyricsKnob::Glow => 0,
            // past its range
            LyricsKnob::Speed => 900,
            LyricsKnob::Size => 100,
        });
        assert_eq!(own.secs(), plain.secs() / 2.5);
        let along = 0.16;
        let (lift, scale, _) = plain.at(plain.secs() * along);
        let (higher, same, dark) = own.at(own.secs() * along);
        assert!((higher - lift * 2.).abs() < 1e-3);
        assert!((same - scale).abs() < 1e-3);
        assert_eq!(dark, 0.);
        assert_eq!(own.keys().last(), Some(&(1., 0., 1., 0.)));
    }
}
