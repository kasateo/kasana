//! The sheet a slide of the recap is laid out on. A slide is designed in units for one wide and
//! one tall window, and the sheet scales that design to the window and centres it, so covers and
//! words keep their places to each other at every size.

use gpui::prelude::*;
use gpui::{App, Div, FontWeight, Hsla, Pixels, SharedString, TextRun, Window, div, px};
use ui::{ActiveTheme as _, Theme, ease_out_expo};

/// What the designs measure, in units.
const WIDE: (f32, f32) = (1280., 720.);
const TALL: (f32, f32) = (480., 800.);
/// How small and how large a unit gets, in pixels.
const UNITS: (f32, f32) = (0.3, 2.6);
/// The strip at the top of the stage that the controls take, in pixels, and the first unit of a
/// design with something on it, which never goes under that strip.
pub(super) const HEADER: f32 = 56.;
const FIRST: f32 = 76.;
/// How wide a stage has to be for its height to take the wide design.
const WIDE_FROM: f32 = 1.1;
/// How long something takes to enter, in seconds, and how far below its place it starts.
const ENTRANCE: f32 = 0.8;
const RISE: f32 = 26.;
/// The size text is measured at before it is fitted.
const MEASURED: f32 = 100.;

/// Where the units of a design fall on the stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Sheet {
    /// Whether the tall design is the one laid out.
    pub tall: bool,
    /// The size of the whole stage in pixels.
    pub width: f32,
    pub height: f32,
    unit: f32,
    left: f32,
    top: f32,
}

impl Sheet {
    /// The sheet of a stage `width` by `height` pixels.
    pub fn of(width: f32, height: f32) -> Self {
        let tall = width < height * WIDE_FROM;
        let (across, down) = match tall {
            true => TALL,
            false => WIDE,
        };
        let unit = (width / across)
            .min(height / down)
            .min((height - HEADER) / (down - FIRST))
            .clamp(UNITS.0, UNITS.1);
        Self {
            tall,
            width,
            height,
            unit,
            left: (width - across * unit) / 2.,
            top: ((height - down * unit) / 2.).max(HEADER - FIRST * unit),
        }
    }

    /// The first value on a wide sheet and the second on a tall one.
    pub fn pick<T>(&self, wide: T, tall: T) -> T {
        match self.tall {
            true => tall,
            false => wide,
        }
    }

    pub fn x(&self, units: f32) -> f32 {
        self.left + units * self.unit
    }

    pub fn y(&self, units: f32) -> f32 {
        self.top + units * self.unit
    }

    /// A length in pixels.
    pub fn span(&self, units: f32) -> f32 {
        units * self.unit
    }

    pub fn px(&self, units: f32) -> Pixels {
        px(self.span(units))
    }

    /// The margin beside a slide and the room between both, in units.
    pub fn margin(&self) -> f32 {
        self.pick(64., 24.)
    }

    pub fn room(&self) -> f32 {
        self.pick(WIDE.0, TALL.0) - 2. * self.margin()
    }
}

/// One moment of a slide: the sheet it stands on, how long it has been on, and its colours.
pub(super) struct Frame {
    pub sheet: Sheet,
    /// How long the slide has been on, in seconds. It is past every entrance from the start
    /// while motion is reduced.
    pub time: f32,
    pub accent: Hsla,
    pub theme: Theme,
}

impl Frame {
    pub fn new(sheet: Sheet, time: f32, accent: Hsla, cx: &App) -> Self {
        Self {
            sheet,
            time,
            accent,
            theme: *cx.theme(),
        }
    }

    /// How far something that sets off `delay` seconds in has come, from 0 to 1.
    pub fn entered(&self, delay: f32) -> f32 {
        ease_out_expo(((self.time - delay) / ENTRANCE).clamp(0., 1.))
    }

    /// The same over `span` seconds, for numbers that count and bars that grow.
    pub fn grown(&self, delay: f32, span: f32) -> f32 {
        ease_out_expo(((self.time - delay) / span).clamp(0., 1.))
    }

    /// A box `width` units wide at a place of the design, which rises there `delay` seconds in.
    pub fn at(&self, x: f32, y: f32, width: f32, delay: f32) -> Div {
        let entered = self.entered(delay);
        div()
            .absolute()
            .left(px(self.sheet.x(x)))
            .top(px(self.sheet.y(y + (1. - entered) * RISE)))
            .w(self.sheet.px(width))
            .opacity(entered)
    }

    /// A line of text at a place of the design, cut short at `width` units.
    pub fn line(&self, x: f32, y: f32, width: f32, delay: f32, type_: Type) -> Div {
        self.at(x, y, width, delay)
            .text_size(self.sheet.px(type_.size))
            .line_height(self.sheet.px(type_.size * type_.leading))
            .font_weight(type_.weight)
            .text_color(type_.color)
            .truncate()
    }

    /// The heading of a slide.
    pub fn heading(&self, text: impl Into<SharedString>) -> Div {
        let size = self.sheet.pick(44., 34.);
        self.line(
            self.sheet.margin(),
            self.sheet.pick(80., 88.),
            self.sheet.room(),
            0.,
            self.strong(size),
        )
        .child(text.into())
    }

    /// Bold type in the text colour.
    pub fn strong(&self, size: f32) -> Type {
        Type {
            size,
            leading: 1.15,
            weight: FontWeight::BOLD,
            color: self.theme.foreground,
        }
    }

    /// Type for a name in a list.
    pub fn plain(&self, size: f32) -> Type {
        Type {
            weight: FontWeight::SEMIBOLD,
            leading: 1.3,
            ..self.strong(size)
        }
    }

    /// Quiet type for what explains a number.
    pub fn quiet(&self, size: f32) -> Type {
        Type {
            weight: FontWeight::MEDIUM,
            leading: 1.4,
            color: self.theme.muted_foreground,
            ..self.strong(size)
        }
    }

    /// The largest size from `least` to `most` units at which `text` fits on one bold line of
    /// `room` units.
    pub fn fitted(&self, text: &str, most: f32, least: f32, room: f32, window: &Window) -> f32 {
        let text = SharedString::from(text.to_owned());
        let mut font = window.text_style().font();
        font.weight = FontWeight::BOLD;
        let run = TextRun {
            len: text.len(),
            font,
            color: self.theme.foreground,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let width = window
            .text_system()
            .shape_line(text, px(MEASURED), &[run], None)
            .width;
        match width > Pixels::ZERO {
            true => (room * MEASURED / f32::from(width)).clamp(least, most),
            false => most,
        }
    }
}

/// How a line is set, its size in units.
#[derive(Clone, Copy)]
pub(super) struct Type {
    pub size: f32,
    pub leading: f32,
    pub weight: FontWeight,
    pub color: Hsla,
}

impl Type {
    pub fn colored(self, color: Hsla) -> Self {
        Self { color, ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_design_fits_the_stage_below_the_controls() {
        for (width, height) in [(1280., 760.), (3440., 1400.), (480., 320.), (700., 900.)] {
            let sheet = Sheet::of(width, height);
            let (across, down) = sheet.pick(WIDE, TALL);
            assert!(sheet.span(across) <= width + 0.01 && sheet.span(down) <= height + 0.01);
            assert!((sheet.x(across / 2.) - width / 2.).abs() < 0.01);
            assert!(sheet.y(FIRST) >= HEADER - 0.01 && sheet.y(down) <= height + 0.01);
        }
        assert!(Sheet::of(480., 900.).tall && !Sheet::of(1280., 760.).tall);
    }
}
