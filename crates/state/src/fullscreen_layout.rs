//! The widgets of the fullscreen now playing shell, placed freely by the layout editor.
//!
//! Custom. The placements themselves live in the shared freeform model ([`crate::freeform`]),
//! under the scope [`SCOPE`] of the `[freeform]` table. While that layout is stock the shell draws
//! its own responsive layout untouched. The first change seeds every widget with where it stood
//! on screen, so the canvas starts out looking exactly like the stock layout, and from then on
//! each widget floats where the listener puts it.
//!
//! The older `[fullscreen_layout]` table (align, anchor and scale presets) is no longer read; an
//! old file keeps working and simply starts from the stock layout again.

use crate::freeform::{Layout, Placement, Rect, Spot};

/// The freeform scope of the fullscreen shell.
pub const SCOPE: &str = "fullscreen";

/// The smallest scale a text widget takes.
pub const SCALE_MIN: f32 = 0.5;
/// The largest scale a text widget takes.
pub const SCALE_MAX: f32 = 3.;

/// One placeable widget of the fullscreen shell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Element {
    /// The big cover.
    Cover,
    /// The title and artist line.
    Meta,
    /// The seek bar with its clocks.
    Timeline,
    /// The transport row with the Sessions button and the volume.
    Controls,
    /// The lyrics and queue panel the tabs switch.
    Panel,
    /// The tabs that switch the panel.
    Extras,
    /// The spectrum.
    Visualizer,
    /// A panel that always shows the lyrics. Hidden until added.
    Lyrics,
    /// A panel that always shows the queue. Hidden until added.
    Queue,
    /// The time of day. Hidden until added.
    Clock,
    /// The song that plays next. Hidden until added.
    UpNext,
}

/// How a widget is resized in the editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sizing {
    /// One side, kept square: the cover.
    Square,
    /// Width and height: the panels and the visualizer.
    Both,
    /// Width only, the height is the content's: the timeline and the title.
    Width,
    /// The whole widget scales its text, the handle changes the scale.
    Scale,
    /// The widget keeps its own size: the panel tabs.
    Fixed,
}

/// Horizontal alignment of text inside a widget, which follows the side it is anchored to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

impl Element {
    /// Every widget, in the order the edit tray lists them.
    pub const ALL: [Element; 11] = [
        Element::Cover,
        Element::Meta,
        Element::Timeline,
        Element::Controls,
        Element::Panel,
        Element::Extras,
        Element::Visualizer,
        Element::Lyrics,
        Element::Queue,
        Element::Clock,
        Element::UpNext,
    ];

    /// The Fluent key naming the widget.
    pub fn label_key(self) -> &'static str {
        match self {
            Element::Cover => "fs-edit-cover",
            Element::Meta => "fs-edit-meta",
            Element::Timeline => "fs-edit-timeline",
            Element::Controls => "fs-edit-controls",
            Element::Panel => "fs-edit-panel",
            Element::Extras => "fs-edit-extras",
            Element::Visualizer => "fs-edit-visualizer",
            Element::Lyrics => "fs-edit-lyrics",
            Element::Queue => "fs-edit-queue",
            Element::Clock => "fs-edit-clock",
            Element::UpNext => "fs-edit-up-next",
        }
    }

    /// The widget id in the freeform layout, also used for element ids.
    pub fn id(self) -> &'static str {
        match self {
            Element::Cover => "cover",
            Element::Meta => "meta",
            Element::Timeline => "timeline",
            Element::Controls => "controls",
            Element::Panel => "panel",
            Element::Extras => "extras",
            Element::Visualizer => "visualizer",
            Element::Lyrics => "lyrics",
            Element::Queue => "queue",
            Element::Clock => "clock",
            Element::UpNext => "up-next",
        }
    }

    /// The widget of `id`.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|element| element.id() == id)
    }

    /// How the editor resizes the widget.
    pub fn sizing(self) -> Sizing {
        match self {
            Element::Cover => Sizing::Square,
            Element::Panel | Element::Lyrics | Element::Queue | Element::Visualizer => Sizing::Both,
            Element::Meta
            | Element::Timeline
            | Element::Controls
            | Element::UpNext
            | Element::Clock => Sizing::Width,
            Element::Extras => Sizing::Fixed,
        }
    }

    /// Whether the widget only exists in a customised layout and stays hidden until added.
    pub fn optional(self) -> bool {
        matches!(
            self,
            Element::Lyrics | Element::Queue | Element::Clock | Element::UpNext
        )
    }

    /// Where the widget stands in a canvas `canvas` (`w`, `h`) big when nothing placed it and the
    /// stock layout never measured it: roughly the stock wide layout, and empty corners for the
    /// widgets the stock layout lacks. `natural` is the widget's own size where it has one.
    pub fn fallback(self, canvas: (f32, f32), natural: (f32, f32)) -> Rect {
        let (w, h) = canvas;
        let side = (h * 0.46).min(w * 0.34).min(520.).max(96.);
        let deck = (w * 0.4).min(420.).max(160.);
        let centred = |width: f32, y: f32, height: f32| Rect::new((w - width) / 2., y, width, height);
        match self {
            Element::Cover => centred(side, h * 0.1, side),
            Element::Meta => centred(side * 1.5, h * 0.1 + side + 20., natural.1.max(56.)),
            Element::Timeline => centred(deck, h - 150., natural.1.max(20.)),
            Element::Controls => centred(deck, h - 110., natural.1.max(48.)),
            Element::Panel => Rect::new(w * 0.52, 56., w * 0.44, (h - 150.).max(120.)),
            Element::Extras => Rect::new(w - natural.0 - 96., h - 60., natural.0, natural.1),
            Element::Visualizer => Rect::new(0., h * 0.72, w, h * 0.28),
            Element::Lyrics => Rect::new(w * 0.04, 72., w * 0.3, h * 0.6),
            Element::Queue => Rect::new(w * 0.66, 72., w * 0.3, h * 0.6),
            Element::Clock => Rect::new(32., 56., natural.0, natural.1),
            Element::UpNext => Rect::new(32., h - 96., (w * 0.24).max(200.), natural.1.max(40.)),
        }
    }
}

/// The fullscreen view of a freeform layout.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FullscreenLayout(pub Layout);

impl FullscreenLayout {
    /// Whether nothing was changed, which keeps the stock responsive layout.
    pub fn is_stock(&self) -> bool {
        self.0.is_stock()
    }

    /// Whether `element` shows. An optional widget shows only once added.
    pub fn visible(&self, element: Element) -> bool {
        match element.optional() {
            true => self
                .0
                .widgets
                .get(element.id())
                .is_some_and(|placement| placement.visible),
            false => self.0.get(element.id()).visible,
        }
    }

    /// The placement of `element`.
    pub fn placement(&self, element: Element) -> Placement {
        self.0.get(element.id())
    }

    /// The widgets that are hidden, in tray order.
    pub fn hidden(&self) -> Vec<Element> {
        Element::ALL
            .into_iter()
            .filter(|element| !self.visible(*element))
            .collect()
    }

    /// The scale of `element`, kept in range.
    pub fn scale(&self, element: Element) -> f32 {
        self.placement(element).scale.clamp(SCALE_MIN, SCALE_MAX)
    }

    /// How text in `element` aligns: with the side the widget is anchored to.
    pub fn align(&self, element: Element) -> Align {
        match self.placement(element).spot.map(|spot| spot.anchor.factors().0) {
            Some(x) if x < 0.25 => Align::Left,
            Some(x) if x > 0.75 => Align::Right,
            _ => Align::Center,
        }
    }

    /// Where `element` draws in a canvas `canvas` big, given `natural`, the size its content drew
    /// at last frame (scale included), and where the stock layout last drew it.
    pub fn rect(
        &self,
        element: Element,
        canvas: (f32, f32),
        natural: (f32, f32),
        measured: Option<Rect>,
    ) -> Rect {
        let placement = self.placement(element);
        let base = measured
            .filter(|rect| rect.w > 0. && rect.h > 0.)
            .unwrap_or_else(|| element.fallback(canvas, natural));
        let (mut w, mut h) = (placement.w.unwrap_or(base.w), placement.h.unwrap_or(base.h));
        match element.sizing() {
            Sizing::Square => h = w,
            Sizing::Width => h = if natural.1 > 0. { natural.1 } else { base.h },
            Sizing::Scale | Sizing::Fixed if natural.0 > 0. => (w, h) = natural,
            Sizing::Scale | Sizing::Fixed | Sizing::Both => {}
        }
        let (x, y) = match placement.spot {
            Some(spot) => spot.origin((w, h), canvas),
            None => (base.x, base.y),
        };
        Rect::new(x, y, w, h)
    }
}

/// Seeds every widget of `layout` that has no spot yet with where `measure` says it stood, so a
/// layout changed for the first time keeps every other widget exactly where the stock layout drew
/// it. Widgets `measure` knows nothing of keep their fallback place. Optional widgets are left
/// alone, they come in through [`add`].
pub fn seed(
    layout: &mut Layout,
    canvas: (f32, f32),
    mut measure: impl FnMut(Element) -> Option<Rect>,
) {
    for element in Element::ALL {
        if element.optional() {
            continue;
        }
        let placement = layout.get(element.id());
        if placement.spot.is_some() {
            continue;
        }
        let Some(rect) = measure(element).filter(|rect| rect.w > 0. && rect.h > 0.) else {
            continue;
        };
        layout.update(element.id(), |placement| {
            placement.spot = Some(Spot::from_rect(rect, canvas));
            match element.sizing() {
                Sizing::Square | Sizing::Width => placement.w = Some(rect.w),
                Sizing::Both => {
                    placement.w = Some(rect.w);
                    placement.h = Some(rect.h);
                }
                Sizing::Scale | Sizing::Fixed => {}
            }
            // A seeded widget reads like the stock one: no card behind it.
            placement.card = false;
        });
    }
}

/// Shows `element`, placing an optional widget at its fallback spot the first time.
pub fn add(layout: &mut Layout, element: Element, canvas: (f32, f32), natural: (f32, f32)) {
    layout.update(element.id(), |placement| {
        placement.visible = true;
        if placement.spot.is_none() && element.optional() {
            let rect = element.fallback(canvas, natural);
            placement.spot = Some(Spot::from_rect(rect, canvas));
            if matches!(element.sizing(), Sizing::Both | Sizing::Width | Sizing::Square) {
                placement.w = Some(rect.w);
            }
            if element.sizing() == Sizing::Both {
                placement.h = Some(rect.h);
            }
            placement.card = false;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeding_keeps_every_widget_where_it_was_measured() {
        let canvas = (1600., 900.);
        let cover = Rect::new(540., 120., 400., 400.);
        let mut layout = Layout::default();
        seed(&mut layout, canvas, |element| {
            (element == Element::Cover).then_some(cover)
        });
        let fs = FullscreenLayout(layout);
        let rect = fs.rect(Element::Cover, canvas, (0., 0.), None);
        assert!((rect.x - cover.x).abs() < 0.01 && (rect.y - cover.y).abs() < 0.01);
        assert!((rect.w - 400.).abs() < 0.01 && (rect.h - 400.).abs() < 0.01);
    }

    #[test]
    fn optional_widgets_hide_until_added() {
        let mut layout = Layout::default();
        assert!(!FullscreenLayout(layout.clone()).visible(Element::Clock));
        add(&mut layout, Element::Clock, (1200., 800.), (80., 30.));
        assert!(FullscreenLayout(layout.clone()).visible(Element::Clock));
        layout.set_visible("clock", false);
        assert!(!FullscreenLayout(layout).visible(Element::Clock));
    }

    #[test]
    fn ids_read_back() {
        for element in Element::ALL {
            assert_eq!(Element::from_id(element.id()), Some(element));
        }
    }
}
