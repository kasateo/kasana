use gpui::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::OnceLock;
use std::time::Instant;

use gpui::{
    App, Background, Bounds, Corners, Div, Hsla, IntoElement, PathBuilder, Pixels, Point,
    RenderOnce, ShaderInstance, SharedString, StyleRefinement, Window, canvas, div,
    linear_color_stop, linear_gradient, point, px, relative,
};
use i18n::t;

use crate::motion::animates;
use crate::shader::Effect;
use crate::snapped;
use crate::theme::{ActiveTheme as _, legible};

const GAP: f32 = 3.;
/// How many points a drifting curve is sampled at across the box.
const SAMPLES: usize = 40;
/// How many curtains the aurora hangs, how far the hue of each strays from the one before it, and
/// how much its blur softens them.
const CURTAINS: usize = 3;
const STRAY: f32 = 0.07;
const CURTAIN_BLUR: f32 = 16.;
/// How many threads the silk is woven of.
const THREADS: usize = 11;
/// About how many pills stand across the box, and the narrowest and widest one may take, its gap
/// included.
const PILLS: f32 = 60.;
const PITCH: [f32; 2] = [7., 14.];
/// The share of its pitch a pill fills.
const PILL: f32 = 0.55;
const OPACITY: f32 = 0.32;
const STROKE: f32 = 2.;
const CHANNELS: [f32; 2] = [0.62, 1.];
const GLOW: f32 = 10.;
/// How many of the glow's standard deviations its blur carries past the line. The glow is cut to
/// a corner this much wider than the window's, so the blur runs out before the window's curve.
const GLOW_REACH: f32 = 3.;
const GLOW_STROKE: f32 = 2.4;
const GLOW_OPACITY: f32 = 0.9;
const FILL: f32 = 0.22;
const FILL_BASE: f32 = 0.05;
const LINE_BLUR: f32 = 0.7;
/// How many times smaller across each side the glow is drawn before it is stretched back over the
/// box. Nothing in it is sharper than its blur, so the stretch does not show, and the blur runs on
/// a quarter of the pixels.
const GLOW_SHRINK: f32 = 2.;
/// How many straight edges stand in for a quarter circle when a shape is cut to a rounded corner.
const ARC_STEPS: usize = 12;
/// How many straight edges stand in for each span of the wave when it is flattened for cutting.
const WAVE_STEPS: usize = 8;
/// How far past the glow's line, in logical pixels of its shrunk box, a column of it shades:
/// enough for the line's soft edge.
const GLOW_COLUMN_REACH: f32 = 2.;

/// Draws the glow's line on the GPU, a column of the wave per instance.
static GLOW_LINE: Effect = Effect::new(
    "kasana-wave-glow",
    include_str!("../shaders/wave_glow.wgsl"),
);

/// How the spectrum is drawn behind the fullscreen artwork.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VisualizerStyle {
    None,
    Bars,
    #[default]
    Wave,
    /// The wave's line alone, without its body.
    Line,
    /// Bars growing up and down from the middle.
    Mirror,
    /// Soft curtains of light swaying over the floor.
    Aurora,
    /// Fine threads woven around the middle, opening with the music.
    Silk,
    /// Round pills around the middle, the lowest bands at the centre.
    Pulse,
}

impl VisualizerStyle {
    pub const ALL: [Self; 8] = [
        Self::None,
        Self::Bars,
        Self::Wave,
        Self::Line,
        Self::Mirror,
        Self::Aurora,
        Self::Silk,
        Self::Pulse,
    ];

    pub fn shown(self) -> bool {
        self != Self::None
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Bars => "bars",
            Self::Wave => "wave",
            Self::Line => "line",
            Self::Mirror => "mirror",
            Self::Aurora => "aurora",
            Self::Silk => "silk",
            Self::Pulse => "pulse",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id {
            "none" => Self::None,
            "bars" => Self::Bars,
            "line" => Self::Line,
            "mirror" => Self::Mirror,
            "aurora" => Self::Aurora,
            "silk" => Self::Silk,
            "pulse" => Self::Pulse,
            _ => Self::default(),
        }
    }

    /// What of the style the listener can turn, in the order settings list it.
    pub fn knobs(self) -> &'static [Knob] {
        match self {
            Self::None => &[],
            Self::Bars | Self::Mirror => &[Knob::Height, Knob::Opacity, Knob::Gap, Knob::Rounding],
            Self::Wave => &[
                Knob::Height,
                Knob::Opacity,
                Knob::Thickness,
                Knob::Glow,
                Knob::Fill,
            ],
            Self::Line => &[Knob::Height, Knob::Opacity, Knob::Thickness, Knob::Glow],
            Self::Aurora => &[
                Knob::Height,
                Knob::Opacity,
                Knob::Speed,
                Knob::Softness,
                Knob::Spread,
            ],
            Self::Silk => &[
                Knob::Height,
                Knob::Opacity,
                Knob::Thickness,
                Knob::Count,
                Knob::Speed,
                Knob::Twist,
            ],
            Self::Pulse => &[
                Knob::Height,
                Knob::Opacity,
                Knob::Count,
                Knob::Width,
                Knob::Fade,
            ],
        }
    }

    /// The localized name. Resolved at render, never stored.
    pub fn label(self) -> SharedString {
        match self {
            Self::None => t!("settings-visualizer-style-none"),
            Self::Bars => t!("settings-visualizer-style-bars"),
            Self::Wave => t!("settings-visualizer-style-wave"),
            Self::Line => t!("settings-visualizer-style-line"),
            Self::Mirror => t!("settings-visualizer-style-mirror"),
            Self::Aurora => t!("settings-visualizer-style-aurora"),
            Self::Silk => t!("settings-visualizer-style-silk"),
            Self::Pulse => t!("settings-visualizer-style-pulse"),
        }
    }
}

/// Something about a style the listener can turn, as a percent of how the style is drawn on its
/// own. What a rounded corner or the like starts from is `Knob::usual`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    Height,
    Opacity,
    Gap,
    Rounding,
    Thickness,
    Glow,
    Fill,
    Speed,
    Softness,
    Spread,
    Count,
    Twist,
    Width,
    Fade,
}

impl Knob {
    pub const ALL: [Self; 14] = [
        Self::Height,
        Self::Opacity,
        Self::Gap,
        Self::Rounding,
        Self::Thickness,
        Self::Glow,
        Self::Fill,
        Self::Speed,
        Self::Softness,
        Self::Spread,
        Self::Count,
        Self::Twist,
        Self::Width,
        Self::Fade,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Height => "height",
            Self::Opacity => "opacity",
            Self::Gap => "gap",
            Self::Rounding => "rounding",
            Self::Thickness => "thickness",
            Self::Glow => "glow",
            Self::Fill => "fill",
            Self::Speed => "speed",
            Self::Softness => "softness",
            Self::Spread => "spread",
            Self::Count => "count",
            Self::Twist => "twist",
            Self::Width => "width",
            Self::Fade => "fade",
        }
    }

    /// The localized name. Resolved at render, never stored.
    pub fn label(self) -> SharedString {
        match self {
            Self::Height => t!("settings-visualizer-knob-height"),
            Self::Opacity => t!("settings-visualizer-knob-opacity"),
            Self::Gap => t!("settings-visualizer-knob-gap"),
            Self::Rounding => t!("settings-visualizer-knob-rounding"),
            Self::Thickness => t!("settings-visualizer-knob-thickness"),
            Self::Glow => t!("settings-visualizer-knob-glow"),
            Self::Fill => t!("settings-visualizer-knob-fill"),
            Self::Speed => t!("settings-visualizer-knob-speed"),
            Self::Softness => t!("settings-visualizer-knob-softness"),
            Self::Spread => t!("settings-visualizer-knob-spread"),
            Self::Count => t!("settings-visualizer-knob-count"),
            Self::Twist => t!("settings-visualizer-knob-twist"),
            Self::Width => t!("settings-visualizer-knob-width"),
            Self::Fade => t!("settings-visualizer-knob-fade"),
        }
    }

    /// The least and the most it turns to, in percent.
    pub fn range(self) -> (u16, u16) {
        match self {
            Self::Height => (40, 200),
            Self::Opacity => (20, 300),
            Self::Rounding => (0, 100),
            Self::Thickness => (40, 300),
            Self::Count => (40, 200),
            Self::Width => (40, 160),
            Self::Fade => (0, 200),
            Self::Gap
            | Self::Glow
            | Self::Fill
            | Self::Speed
            | Self::Softness
            | Self::Spread
            | Self::Twist => (0, 300),
        }
    }

    /// Where it stands until the listener turns it.
    pub fn usual(self) -> u16 {
        match self {
            Self::Rounding => 0,
            _ => 100,
        }
    }
}

/// How far every knob of one style is turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tuning([u16; Knob::ALL.len()]);

impl Default for Tuning {
    fn default() -> Self {
        Self(Knob::ALL.map(Knob::usual))
    }
}

impl Tuning {
    /// Turns `knob` to `percent`, kept within its range.
    pub fn turn(&mut self, knob: Knob, percent: u16) {
        let (least, most) = knob.range();
        self.0[knob as usize] = percent.clamp(least, most);
    }

    pub fn percent(&self, knob: Knob) -> u16 {
        self.0[knob as usize]
    }

    /// The share of its usual self `knob` is turned to, 1 for a knob left alone.
    fn of(&self, knob: Knob) -> f32 {
        f32::from(self.percent(knob)) / 100.
    }
}

/// A frame of the spectrum as the visualizer draws it: one band set per channel.
#[derive(Clone, Debug, Default)]
pub struct Levels {
    pub left: Vec<f32>,
    pub right: Vec<f32>,
}

impl Levels {
    /// Both channels folded together, the louder of the two per band. What the bars draw.
    pub fn mixed(&self) -> Vec<f32> {
        let mut bands = self.left.clone();
        bands.resize(bands.len().max(self.right.len()), 0.);
        for (band, right) in bands.iter_mut().zip(&self.right) {
            *band = band.max(*right);
        }
        bands
    }

    /// Every band `by` times as tall, up to the full height.
    fn scaled(self, by: f32) -> Self {
        let scale = |bands: Vec<f32>| {
            bands
                .into_iter()
                .map(|band| (band * by).clamp(0., 1.))
                .collect()
        };
        Self {
            left: scale(self.left),
            right: scale(self.right),
        }
    }
}

/// How far the drifting styles have swayed, in seconds.
fn drift() -> f32 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed().as_secs_f32()
}

/// Every band eased into its neighbours, so a curve through them rolls rather than spikes.
fn softened(bands: &[f32]) -> Vec<f32> {
    let last = bands.len().saturating_sub(1);
    let at = |index: isize| bands[index.clamp(0, last as isize) as usize].clamp(0., 1.);
    (0..bands.len() as isize)
        .map(|index| {
            at(index) * 0.4
                + (at(index - 1) + at(index + 1)) * 0.22
                + (at(index - 2) + at(index + 2)) * 0.08
        })
        .collect()
}

/// The level at `along`, from 0 at the lowest band to 1 at the highest, between the two nearest.
fn sampled(bands: &[f32], along: f32) -> f32 {
    let Some(last) = bands.len().checked_sub(1) else {
        return 0.;
    };
    let place = along.clamp(0., 1.) * last as f32;
    let below = place.floor() as usize;
    let above = (below + 1).min(last);
    bands[below] + (bands[above] - bands[below]) * place.fract()
}

#[derive(IntoElement)]
pub struct Visualizer {
    base: Div,
    levels: Levels,
    max: Pixels,
    style: VisualizerStyle,
    tint: Option<Hsla>,
    behind: Option<Hsla>,
    corner: Option<Pixels>,
    tuning: Tuning,
    edge: bool,
}

impl Visualizer {
    #[track_caller]
    pub fn new(levels: Levels, max: Pixels) -> Self {
        Self {
            base: div(),
            levels,
            max,
            style: VisualizerStyle::default(),
            tint: None,
            behind: None,
            corner: None,
            tuning: Tuning::default(),
            edge: false,
        }
    }

    /// Rounds the box's bottom corners, for a visualizer that sits flush with the bottom of a
    /// rounded window. GPUI clips only to rectangles, so every bar and the wave are cut to the
    /// curve before they are painted.
    pub fn corner_radius(mut self, radius: Pixels) -> Self {
        self.corner = Some(radius);
        self
    }

    /// Runs the bars on below the box, for a visualizer standing on the window's bottom edge.
    /// A blur over that edge reads past it, and GPUI carries a quad on past the edge only when it
    /// is taller than the margin it draws there, so short bars would leave the blur dark spots.
    pub fn on_window_edge(mut self) -> Self {
        self.edge = true;
        self
    }

    pub fn style_kind(mut self, style: VisualizerStyle) -> Self {
        self.style = style;
        self
    }

    /// How the listener turned the knobs of the style.
    pub fn tuning(mut self, tuning: Tuning) -> Self {
        self.tuning = tuning;
        self
    }

    /// Defaults to the theme's primary; a caller that knows what is actually behind the
    /// visualizer — a cover-derived backdrop, say — passes its own.
    pub fn tint(mut self, tint: Hsla) -> Self {
        self.tint = Some(tint);
        self
    }

    pub fn behind(mut self, behind: Hsla) -> Self {
        self.behind = Some(behind);
        self
    }
}

impl Styled for Visualizer {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl RenderOnce for Visualizer {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            mut base,
            levels,
            max,
            style,
            tint,
            behind,
            corner,
            tuning,
            edge,
        } = self;
        let corner = corner.filter(|radius| *radius > Pixels::ZERO);
        let theme = *cx.theme();
        let overrides = std::mem::take(base.style());
        let color = legible(
            tint.unwrap_or(theme.primary),
            behind.unwrap_or(theme.background),
        );

        // The drift stands still for a listener who turned motion down.
        let drift = match animates(cx) {
            true => drift(),
            false => 0.,
        };
        let levels = levels.scaled(tuning.of(Knob::Height));
        let faded = |opacity: f32| {
            let opacity = opacity * tuning.of(Knob::Opacity);
            color.opacity(opacity.min(1.))
        };
        let base = base.h(max).relative();
        let mut visualizer = match style {
            VisualizerStyle::None => base,
            VisualizerStyle::Bars => {
                base.child(bars(levels, max, faded(OPACITY), corner, tuning, edge))
            }
            VisualizerStyle::Mirror => {
                base.child(mirror(levels, max, faded(OPACITY), corner, tuning))
            }
            VisualizerStyle::Wave | VisualizerStyle::Line => base
                .when(tuning.percent(Knob::Glow) > 0, |this| {
                    this.child(glow(levels.clone(), color, corner, tuning))
                })
                .child(line(levels, color, corner, style, tuning)),
            VisualizerStyle::Aurora => base.child(aurora(levels, color, drift, corner, tuning)),
            VisualizerStyle::Silk => base.child(silk(levels, color, drift, corner, tuning)),
            VisualizerStyle::Pulse => base.child(pulse(levels, color, tuning)),
        };

        visualizer.style().refine(&overrides);
        visualizer
    }
}

/// Bars growing up and down from the middle.
fn mirror(
    levels: Levels,
    max: Pixels,
    color: Hsla,
    corner: Option<Pixels>,
    tuning: Tuning,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let outline = corner.map(|radius| outline(bounds, radius));
            let middle = bounds.origin.y + bounds.size.height - max / 2.;
            let round = tuning.of(Knob::Rounding);
            for (left, right, level) in columned(bounds, &levels.mixed(), tuning) {
                let half = max * level / 2.;
                if half <= px(0.5) {
                    continue;
                }
                let bar =
                    Bounds::from_corners(point(left, middle - half), point(right, middle + half));
                let radius = (right - left).min(half * 2.) / 2. * round;
                bar_in(
                    bounds,
                    bar,
                    Corners::all(radius),
                    color,
                    corner,
                    &outline,
                    window,
                );
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The left and right edge of every band's column across `bounds`, with its level.
fn columned(bounds: Bounds<Pixels>, levels: &[f32], tuning: Tuning) -> Vec<(Pixels, Pixels, f32)> {
    let pitch = bounds.size.width / levels.len().max(1) as f32;
    // however wide the gap, a sliver of the bar is left
    let gap = px(GAP * tuning.of(Knob::Gap)).min(pitch * 0.8);
    let width = (bounds.size.width + gap) / levels.len().max(1) as f32 - gap;
    if width <= Pixels::ZERO {
        return Vec::new();
    }
    levels
        .iter()
        .enumerate()
        .map(|(index, level)| {
            let left = bounds.origin.x + (width + gap) * index as f32;
            (left, left + width, level.clamp(0., 1.))
        })
        .collect()
}

/// Paints `bar`, cut to the window's rounded corner where it reaches one.
fn bar_in(
    bounds: Bounds<Pixels>,
    bar: Bounds<Pixels>,
    corners: Corners<Pixels>,
    color: Hsla,
    corner: Option<Pixels>,
    outline: &Option<Vec<Point<Pixels>>>,
    window: &mut Window,
) {
    let cornered = corner.is_some_and(|radius| {
        (bar.left() < bounds.left() + radius || bar.right() > bounds.right() - radius)
            && bar.bottom() > bounds.bottom() - radius
    });
    match (outline, cornered) {
        (Some(outline), true) => {
            let shape = vec![
                bar.origin,
                bar.top_right(),
                bar.bottom_right(),
                bar.bottom_left(),
            ];
            polygon(&cut(shape, outline), color, window);
        }
        _ => window.paint_quad(gpui::fill(bar, color).corner_radii(corners)),
    }
}

/// Curtains of light standing on the floor, each swaying at its own pace and in a hue of its own
/// beside the colour. Painted small and stretched like the glow, since nothing in them is sharp.
fn aurora(levels: Levels, color: Hsla, drift: f32, corner: Option<Pixels>, tuning: Tuning) -> Div {
    let softness = px(CURTAIN_BLUR * tuning.of(Knob::Softness));
    clipped(corner).child(
        div()
            .absolute()
            .top_0()
            .left_0()
            .w(relative(1. / GLOW_SHRINK))
            .h(relative(1. / GLOW_SHRINK))
            .when(softness > Pixels::ZERO, |this| {
                this.blur(softness / GLOW_SHRINK)
            })
            .layer_scale(GLOW_SHRINK)
            .layer_scale_origin(point(0., 0.))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        curtains(bounds, &levels, color, drift, tuning, window)
                    },
                )
                .size_full(),
            ),
    )
}

/// A box over the whole visualizer that cuts a blur to its sides and to the `corner` of what it
/// lies in.
fn clipped(corner: Option<Pixels>) -> Div {
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .when_some(corner, |this, corner| this.rounded_b(corner).clip_corners())
}

fn curtains(
    bounds: Bounds<Pixels>,
    levels: &Levels,
    color: Hsla,
    drift: f32,
    tuning: Tuning,
    window: &mut Window,
) {
    if levels.left.len() < 2 || bounds.size.width <= px(0.) {
        return;
    }
    let bands = softened(&softened(&levels.mixed()));
    // they hang past the sides and the floor by as far as the blur reaches, so no edge fades out
    let past = px(CURTAIN_BLUR * GLOW_REACH * tuning.of(Knob::Softness)) / GLOW_SHRINK;
    let floor = bounds.origin.y + bounds.size.height;
    let (left, wide) = (bounds.origin.x - past, bounds.size.width + past * 2.);
    for curtain in 0..CURTAINS {
        let order = curtain as f32;
        let pace = (0.32 + order * 0.13) * tuning.of(Knob::Speed);
        let points: Vec<_> = (0..=SAMPLES)
            .map(|sample| {
                let along = sample as f32 / SAMPLES as f32;
                // every curtain reads the bands from another place, wandering as it sways
                let sway = (along * TAU * (0.8 + order * 0.35) + drift * pace + order * 2.1).sin();
                let read = (along * 0.75 + order * 0.1 + sway * 0.07).clamp(0., 1.);
                let folds = 0.78 + 0.22 * (along * TAU * 2.3 - drift * pace * 1.7 + order).sin();
                let tall = (sampled(&bands, read) * folds * 1.45).min(1.);
                point(left + wide * along, floor - bounds.size.height * tall)
            })
            .collect();
        let hue = (color.h + STRAY * tuning.of(Knob::Spread) * (order - 1.)).rem_euclid(1.);
        let paint = Hsla { h: hue, ..color };
        let weight = tuning.of(Knob::Opacity);
        body(
            &points,
            floor + past,
            linear_gradient(
                180.,
                linear_color_stop(paint.opacity((0.12 * weight).min(1.)), 0.),
                linear_color_stop(paint.opacity((0.42 * weight).min(1.)), 1.),
            ),
            None,
            window,
        );
    }
}

/// Threads woven around the middle: each lies a share of the way between the upper and the lower
/// edge of the sound, the lowest bands opening them at the centre.
fn silk(
    levels: Levels,
    color: Hsla,
    drift: f32,
    corner: Option<Pixels>,
    tuning: Tuning,
) -> impl IntoElement {
    let threads = ((THREADS as f32 * tuning.of(Knob::Count)).round() as usize).max(2);
    let drift = drift * 0.9 * tuning.of(Knob::Speed);
    let turns = 1.5 * tuning.of(Knob::Twist);
    let thick = px(STROKE * 0.7 * tuning.of(Knob::Thickness));
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            if levels.left.len() < 2 || levels.right.len() < 2 || bounds.size.width <= px(0.) {
                return;
            }
            let outline = corner.map(|radius| outline(bounds, radius));
            let sides = [softened(&levels.left), softened(&levels.right)];
            let loud = sides[0].iter().sum::<f32>() / sides[0].len() as f32;
            let half = bounds.size.height / 2. - px(STROKE);
            let middle = bounds.origin.y + bounds.size.height / 2.;
            for thread in 0..threads {
                let lean = thread as f32 / (threads - 1) as f32 * 2. - 1.;
                let points: Vec<_> = (0..=SAMPLES)
                    .map(|sample| {
                        let along = sample as f32 / SAMPLES as f32;
                        let out = (along * 2. - 1.).abs();
                        let level = sampled(&sides[usize::from(along > 0.5)], out * 0.85);
                        // the threads meet at both ends and cross as they twist
                        let taper = (along * PI).sin().max(0.).powf(0.7);
                        let twist = (along * TAU * turns + drift + lean * 0.9).sin();
                        let rise = lean * level * 0.95 + twist * loud * 0.35;
                        point(
                            bounds.origin.x + bounds.size.width * along,
                            middle - half * (rise * taper).clamp(-1., 1.),
                        )
                    })
                    .collect();
                let weight = (0.22 + 0.5 * lean.abs().powi(2)) * tuning.of(Knob::Opacity);
                stroke(
                    &points,
                    thick,
                    color.opacity(weight.min(1.)),
                    outline.as_deref(),
                    window,
                );
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Round pills around the middle, tallest at the centre and resting as a row of dots.
fn pulse(levels: Levels, color: Hsla, tuning: Tuning) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            if levels.left.is_empty() || levels.right.is_empty() || bounds.size.width <= px(0.) {
                return;
            }
            let sides = [softened(&levels.left), softened(&levels.right)];
            let pitch = (bounds.size.width / PILLS).clamp(px(PITCH[0]), px(PITCH[1]))
                / tuning.of(Knob::Count);
            let wide = pitch * PILL * tuning.of(Knob::Width);
            let fade = tuning.of(Knob::Fade);
            // an odd count, so one pill stands at the very centre
            let reach = ((bounds.size.width / 2. - pitch) / pitch).floor() as i32;
            let center = bounds.center();
            for place in -reach..=reach {
                let out = place.unsigned_abs() as f32 / reach.max(1) as f32;
                let level = sampled(&sides[usize::from(place > 0)], out * 0.9);
                let taper = 1. - out.powi(3) * 0.75;
                let tall = wide + (bounds.size.height - wide).max(px(0.)) * level * taper;
                let left = center.x + pitch * place as f32 - wide / 2.;
                let pill = Bounds::new(point(left, center.y - tall / 2.), gpui::size(wide, tall));
                let ink =
                    (0.28 + 0.5 * level) * (1. - out * 0.45 * fade) * tuning.of(Knob::Opacity);
                let ink = color.opacity(ink.clamp(0., 1.));
                window.paint_quad(gpui::fill(pill, ink).corner_radii(wide / 2.));
            }
        },
    )
    .absolute()
    .inset_0()
}

/// Paints the bars straight from their levels rather than laying out an element each, so the
/// ones that reach a rounded corner can be cut to it. On the window's `edge` a bar runs on `max`
/// past the floor.
fn bars(
    levels: Levels,
    max: Pixels,
    color: Hsla,
    corner: Option<Pixels>,
    tuning: Tuning,
    edge: bool,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let outline = corner.map(|radius| outline(bounds, radius));
            let floor = bounds.origin.y + bounds.size.height;
            let foot = match edge {
                true => floor + max,
                false => floor,
            };
            let round = tuning.of(Knob::Rounding);
            for (left, right, level) in columned(bounds, &levels.mixed(), tuning) {
                let (left, right) = (snapped(left, window), snapped(right, window));
                let top = snapped(floor - max * level, window);
                if top >= floor {
                    continue;
                }
                let bar = Bounds::from_corners(point(left, top), point(right, floor));
                let radius = ((right - left) / 2.).min(floor - top) * round;
                let corners = Corners {
                    top_left: radius,
                    top_right: radius,
                    ..Corners::default()
                };
                bar_in(bounds, bar, corners, color, corner, &outline, window);
                if foot > floor {
                    let past = Bounds::from_corners(point(left, floor), point(right, foot));
                    window.paint_quad(gpui::fill(past, color));
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

/// The blurred half of the wave, painted in a box `GLOW_SHRINK` times smaller across each side and
/// stretched back over the visualizer, so the blur filters a fraction of the pixels.
fn glow(levels: Levels, color: Hsla, corner: Option<Pixels>, tuning: Tuning) -> Div {
    clipped(corner).child(
        div()
            .absolute()
            .top_0()
            .left_0()
            .w(relative(1. / GLOW_SHRINK))
            .h(relative(1. / GLOW_SHRINK))
            .blur(px(GLOW / GLOW_SHRINK))
            .layer_scale(GLOW_SHRINK)
            .layer_scale_origin(point(0., 0.))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        glow_line(bounds, &levels, color, corner, tuning, window)
                    },
                )
                .size_full(),
            ),
    )
}

fn line(
    levels: Levels,
    color: Hsla,
    corner: Option<Pixels>,
    style: VisualizerStyle,
    mut tuning: Tuning,
) -> impl IntoElement {
    let bare = style == VisualizerStyle::Line;
    if bare {
        tuning.turn(Knob::Fill, 0);
    }
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| wave(bounds, &levels, color, corner, tuning, window),
    )
    .absolute()
    .inset_0()
    .when(!bare, |this| this.blur(px(LINE_BLUR)))
}

/// Paints the wave's line and the body under it into `bounds`.
fn wave(
    bounds: Bounds<Pixels>,
    levels: &Levels,
    color: Hsla,
    corner: Option<Pixels>,
    tuning: Tuning,
    window: &mut Window,
) {
    let channels = [&levels.left, &levels.right];
    if channels.iter().any(|bands| bands.len() < 2) || bounds.size.width <= px(0.) {
        return;
    }
    let width = STROKE * tuning.of(Knob::Thickness);
    let shown = tuning.of(Knob::Opacity);
    let body = (shown * tuning.of(Knob::Fill)).min(1. / FILL);
    let inset = px(width / 2.);
    let floor = bounds.origin.y + bounds.size.height;
    let outline = corner.map(|radius| outline(bounds, radius));

    for (bands, weight) in channels.into_iter().zip(CHANNELS) {
        let points = crests(bounds, bands, inset);
        if body > 0. {
            fill(
                &points,
                floor,
                color,
                weight * body,
                outline.as_deref(),
                window,
            );
        }
        stroke(
            &points,
            px(width),
            color.opacity((OPACITY * 2. * weight * shown).min(1.)),
            outline.as_deref(),
            window,
        );
    }
}

/// Paints the line of the glow into `bounds`, which is the visualizer's box divided by
/// `GLOW_SHRINK` across each side. A whole wave is stroked on the GPU. A wave cut to the window's
/// corners is stroked as a path, since the cut needs more than an instance carries.
fn glow_line(
    bounds: Bounds<Pixels>,
    levels: &Levels,
    color: Hsla,
    corner: Option<Pixels>,
    tuning: Tuning,
    window: &mut Window,
) {
    let channels = [&levels.left, &levels.right];
    if channels.iter().any(|bands| bands.len() < 2) || bounds.size.width <= px(0.) {
        return;
    }
    let width = STROKE * GLOW_STROKE * tuning.of(Knob::Thickness) / GLOW_SHRINK;
    let shown = tuning.of(Knob::Opacity) * tuning.of(Knob::Glow);
    let inset = px(width / 2.);
    let outline =
        corner.map(|radius| outline(bounds, (radius + px(GLOW * GLOW_REACH)) / GLOW_SHRINK));
    for (bands, weight) in channels.into_iter().zip(CHANNELS) {
        let points = crests(bounds, bands, inset);
        let color = color.opacity((OPACITY * 2. * (weight * GLOW_OPACITY) * shown).min(1.));
        match &outline {
            Some(outline) => stroke(&points, px(width), color, Some(outline), window),
            None => columns(&points, inset, color, window),
        }
    }
}

/// Strokes the spline through `points` on the GPU, `half` to either side. Each span of the wave
/// is a column of its own, cut where its points fall to the nearest device pixel, so the columns
/// tile the wave and none blends over another.
fn columns(points: &[Point<Pixels>], half: Pixels, color: Hsla, window: &mut Window) {
    let reach = half + px(GLOW_COLUMN_REACH);
    let last = points.len() - 1;
    // The ends of the wave are cut square across the line, which leans past them where the line
    // does not run level, so the outer columns reach past them.
    let edges: Vec<Pixels> = points
        .iter()
        .enumerate()
        .map(|(index, at)| match index {
            0 => snapped(at.x - reach, window),
            index if index == last => snapped(at.x + reach, window),
            _ => snapped(at.x, window),
        })
        .collect();
    for index in 0..last {
        let (left, right) = (edges[index], edges[index + 1]);
        if right <= left {
            continue;
        }
        let around: [Point<Pixels>; 6] =
            std::array::from_fn(|offset| points[(index + offset).saturating_sub(2).min(last)]);
        // The control points of the three spans bound them, and a control point can stand past
        // the points the wave runs through.
        let Some((high, low)) = around
            .windows(4)
            .filter_map(|four| spans(four).nth(1))
            .flatten()
            .map(|at| (at.y, at.y))
            .reduce(|(high, low), (top, bottom)| (high.min(top), low.max(bottom)))
        else {
            continue;
        };
        let top = snapped(high - reach, window);
        let bottom = snapped(low + reach, window);
        let origin = point(left, top);
        let mut params = [0.; 13];
        for (slot, at) in around.iter().enumerate() {
            params[slot * 2] = (at.x - origin.x).as_f32();
            params[slot * 2 + 1] = (at.y - origin.y).as_f32();
        }
        params[12] = half.as_f32();
        GLOW_LINE.paint(
            Bounds::from_corners(origin, point(right, bottom)),
            ShaderInstance::at(0.).params(0, &params).color(0, color),
            window,
        );
    }
}

/// The points the wave runs through in `bounds`, one per band at the middle of its column and one
/// at each side of the box level with the band beside it. A band of 1 reaches `inset` below the
/// top of the box and a band of 0 `inset` above its floor.
fn crests(bounds: Bounds<Pixels>, bands: &[f32], inset: Pixels) -> Vec<Point<Pixels>> {
    let floor = bounds.origin.y + bounds.size.height;
    let span = (bounds.size.height - inset * 2.).max(px(0.));
    // A band owns a column, not a fence post: its point goes at the middle of the bar the same
    // band draws.
    let step = bounds.size.width / bands.len() as f32;
    let crest = |band: f32| floor - inset - span * band.clamp(0., 1.);
    let mut points = Vec::with_capacity(bands.len() + 2);
    points.push(point(bounds.origin.x, crest(bands[0])));
    points.extend(
        bands.iter().enumerate().map(|(index, band)| {
            point(bounds.origin.x + step * (index as f32 + 0.5), crest(*band))
        }),
    );
    points.push(point(
        bounds.origin.x + bounds.size.width,
        crest(bands[bands.len() - 1]),
    ));
    points
}

/// The spans of a Catmull-Rom spline through `points`, as the start, the two control points
/// and the end of a cubic each. Unlike a quadratic through the midpoints it passes through
/// every point, so a crest lands on its band rather than shy of it.
fn spans(points: &[Point<Pixels>]) -> impl Iterator<Item = [Point<Pixels>; 4]> + '_ {
    (0..points.len() - 1).map(move |index| {
        let before = points[index.saturating_sub(1)];
        let from = points[index];
        let to = points[index + 1];
        let after = points[(index + 2).min(points.len() - 1)];
        [
            from,
            point(
                from.x + (to.x - before.x) / 6.,
                from.y + (to.y - before.y) / 6.,
            ),
            point(
                to.x - (after.x - from.x) / 6.,
                to.y - (after.y - from.y) / 6.,
            ),
            to,
        ]
    })
}

fn trace(builder: &mut PathBuilder, points: &[Point<Pixels>]) {
    builder.move_to(points[0]);
    for [_, first, second, to] in spans(points) {
        builder.cubic_bezier_to(to, first, second);
    }
}

/// The spline through `points` as a polyline, since a curve can only be cut once it is made of
/// straight edges.
fn flatten(points: &[Point<Pixels>]) -> Vec<Point<Pixels>> {
    let mut flat = vec![points[0]];
    for [from, first, second, to] in spans(points) {
        flat.extend((1..=WAVE_STEPS).map(|step| {
            let t = step as f32 / WAVE_STEPS as f32;
            let u = 1. - t;
            let (a, b, c, d) = (u * u * u, 3. * u * u * t, 3. * u * t * t, t * t * t);
            point(
                from.x * a + first.x * b + second.x * c + to.x * d,
                from.y * a + first.y * b + second.y * c + to.y * d,
            )
        }));
    }
    flat
}

fn stroke(
    points: &[Point<Pixels>],
    width: Pixels,
    color: Hsla,
    outline: Option<&[Point<Pixels>]>,
    window: &mut Window,
) {
    let mut builder = PathBuilder::stroke(width);
    match outline {
        None => {
            builder = builder.with_capacity(points.len() * 3, points.len());
            trace(&mut builder, points);
        }
        Some(outline) => {
            let runs = cut_line(&flatten(points), outline);
            if runs.is_empty() {
                return;
            }
            for run in runs {
                builder.add_polygon(&run, false);
            }
        }
    }
    match builder.build() {
        Ok(path) => window.paint_path(path, color),
        Err(error) => log::warn!("visualizer: cannot build the wave: {error}"),
    }
}

/// Paints the body of the wave, fading towards the floor at `bottom`.
fn fill(
    points: &[Point<Pixels>],
    bottom: Pixels,
    color: Hsla,
    weight: f32,
    outline: Option<&[Point<Pixels>]>,
    window: &mut Window,
) {
    let paint = linear_gradient(
        180.,
        linear_color_stop(color.opacity(FILL * weight), 0.),
        linear_color_stop(color.opacity(FILL * FILL_BASE * weight), 1.),
    );
    body(points, bottom, paint, outline, window);
}

/// Paints everything between the spline through `points` and `bottom`.
fn body(
    points: &[Point<Pixels>],
    bottom: Pixels,
    paint: Background,
    outline: Option<&[Point<Pixels>]>,
    window: &mut Window,
) {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return;
    };
    let mut builder = PathBuilder::fill();
    match outline {
        None => {
            builder = builder.with_capacity(points.len() * 3 + 2, points.len() + 3);
            trace(&mut builder, points);
            builder.line_to(point(last.x, bottom));
            builder.line_to(point(first.x, bottom));
            builder.close();
        }
        Some(outline) => {
            let mut shape = flatten(points);
            shape.extend([point(last.x, bottom), point(first.x, bottom)]);
            let shape = cut(shape, outline);
            if shape.len() < 3 {
                return;
            }
            builder.add_polygon(&shape, true);
        }
    }
    match builder.build() {
        Ok(path) => window.paint_path(path, paint),
        Err(error) => log::warn!("visualizer: cannot build the wave body: {error}"),
    }
}

/// `bounds` with its bottom corners rounded by `radius`, as a convex polygon wound clockwise on
/// screen, which is the side `cut` and `cut_line` keep.
fn outline(bounds: Bounds<Pixels>, radius: Pixels) -> Vec<Point<Pixels>> {
    let radius = radius
        .min(bounds.size.width / 2.)
        .min(bounds.size.height / 2.);
    let (left, top) = (bounds.origin.x, bounds.origin.y);
    let (right, bottom) = (left + bounds.size.width, top + bounds.size.height);
    let arc = |center: Point<Pixels>, from: f32| {
        (0..=ARC_STEPS).map(move |step| {
            let angle = from + FRAC_PI_2 * step as f32 / ARC_STEPS as f32;
            point(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            )
        })
    };

    let mut points = vec![point(left, top), point(right, top)];
    points.extend(arc(point(right - radius, bottom - radius), 0.));
    points.extend(arc(point(left + radius, bottom - radius), FRAC_PI_2));
    points
}

/// Keeps the part of the closed `shape` inside the convex `outline`, by Sutherland-Hodgman.
/// The shape itself may be concave.
fn cut(shape: Vec<Point<Pixels>>, outline: &[Point<Pixels>]) -> Vec<Point<Pixels>> {
    let mut kept = shape;
    for (index, &from) in outline.iter().enumerate() {
        let to = outline[(index + 1) % outline.len()];
        let input = std::mem::take(&mut kept);
        for (at, &current) in input.iter().enumerate() {
            let previous = input[(at + input.len() - 1) % input.len()];
            let (now, before) = (side(from, to, current), side(from, to, previous));
            if (now >= 0.) != (before >= 0.) {
                kept.push(between(previous, current, before / (before - now)));
            }
            if now >= 0. {
                kept.push(current);
            }
        }
        if kept.is_empty() {
            break;
        }
    }
    kept
}

/// Keeps the parts of the open line through `points` inside the convex `outline`, as the runs
/// it breaks into. Each segment is cut by Cyrus-Beck.
fn cut_line(points: &[Point<Pixels>], outline: &[Point<Pixels>]) -> Vec<Vec<Point<Pixels>>> {
    let mut runs: Vec<Vec<Point<Pixels>>> = Vec::new();
    let mut open = false;
    for pair in points.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let (mut enter, mut exit) = (0f32, 1f32);
        for (index, &edge) in outline.iter().enumerate() {
            let next = outline[(index + 1) % outline.len()];
            let (near, far) = (side(edge, next, from), side(edge, next, to));
            match (near >= 0., far >= 0.) {
                (false, false) => exit = -1.,
                (false, true) => enter = enter.max(near / (near - far)),
                (true, false) => exit = exit.min(near / (near - far)),
                (true, true) => {}
            }
        }
        if enter > exit {
            open = false;
            continue;
        }
        match runs.last_mut() {
            Some(run) if open && enter <= 0. => run.push(between(from, to, exit)),
            _ => runs.push(vec![between(from, to, enter), between(from, to, exit)]),
        }
        open = exit >= 1.;
    }
    runs
}

/// Which side of the edge from `from` to `to` a point is on. Positive or zero is inside an
/// outline wound clockwise on screen.
fn side(from: Point<Pixels>, to: Point<Pixels>, at: Point<Pixels>) -> f32 {
    (to.x - from.x).as_f32() * (at.y - from.y).as_f32()
        - (to.y - from.y).as_f32() * (at.x - from.x).as_f32()
}

fn between(from: Point<Pixels>, to: Point<Pixels>, t: f32) -> Point<Pixels> {
    point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t)
}

fn polygon(points: &[Point<Pixels>], color: impl Into<Background>, window: &mut Window) {
    if points.len() < 3 {
        return;
    }
    let mut builder = PathBuilder::fill();
    builder.add_polygon(points, true);
    match builder.build() {
        Ok(path) => window.paint_path(path, color),
        Err(error) => log::warn!("visualizer: cannot build a bar: {error}"),
    }
}
