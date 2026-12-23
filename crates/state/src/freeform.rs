//! Free placement of any element of a window: the model behind the freeform layout editor.
//!
//! Custom (fork). Public API, kept stable for every shell that reuses it:
//!
//! - [`Freeform`]: the `[freeform]` table of `settings.toml`, one [`Layout`] per *scope* (a
//!   window or shell, such as `"main"` or `"fullscreen"`). Read it with
//!   `AppSettings::free_layout(scope)` and change it with `AppSettings::edit_freeform(scope, |layout| …, cx)`.
//! - [`Layout`]: widget id → [`Placement`], plus named presets. A widget the map does not hold
//!   keeps its stock place, so an untouched layout is the stock look.
//! - [`Placement`]: whether the widget shows, where it floats ([`Spot`], `None` = its stock,
//!   native place in its bar), an explicit size (`w`/`h`, logical pixels), a scale for shells that
//!   can scale, its z order among floating widgets, its opacity and whether a floating widget
//!   gets a card behind it.
//! - [`Spot`]: a point anchored to one of nine points of the canvas ([`Anchor`]). `x`/`y` are the
//!   offset of the widget's same point from the canvas's, as fractions of the canvas's width and
//!   height, so a widget pinned near the right edge stays near it when the window resizes.
//! - Pure geometry for editors: [`Spot::from_rect`], [`Spot::origin`], [`snap_axis`], [`Rect`].
//!
//! Nothing here knows of gpui; the views crate's `shared::freeform` draws and edits it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// One of the nine points of a canvas a floating widget is anchored to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Anchor {
    #[default]
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Anchor {
    /// Where the anchor stands across and down, each 0 (start), 0.5 (centre) or 1 (end).
    pub fn factors(self) -> (f32, f32) {
        use Anchor::*;
        let x = match self {
            TopLeft | Left | BottomLeft => 0.,
            Top | Center | Bottom => 0.5,
            TopRight | Right | BottomRight => 1.,
        };
        let y = match self {
            TopLeft | Top | TopRight => 0.,
            Left | Center | Right => 0.5,
            BottomLeft | Bottom | BottomRight => 1.,
        };
        (x, y)
    }

    /// The anchor whose factors are `x` and `y`, each read as start under a third, end over two
    /// thirds and centre between.
    pub fn nearest(x: f32, y: f32) -> Self {
        use Anchor::*;
        let band = |value: f32| match value {
            v if v < 1. / 3. => 0,
            v if v > 2. / 3. => 2,
            _ => 1,
        };
        match (band(x), band(y)) {
            (0, 0) => TopLeft,
            (1, 0) => Top,
            (2, 0) => TopRight,
            (0, 1) => Left,
            (1, 1) => Center,
            (2, 1) => Right,
            (0, _) => BottomLeft,
            (1, _) => Bottom,
            _ => BottomRight,
        }
    }
}

/// A rectangle in logical pixels: its left, top, width and height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn centre(&self) -> (f32, f32) {
        (self.x + self.w / 2., self.y + self.h / 2.)
    }

    /// This rectangle moved inside `canvas` (`w`, `h`) as far as it fits.
    pub fn kept_in(mut self, canvas: (f32, f32)) -> Self {
        self.x = self.x.min(canvas.0 - self.w).max(0.);
        self.y = self.y.min(canvas.1 - self.h).max(0.);
        self
    }

    /// This rectangle with the `sides` dragged by `dx`, `dy`, none smaller than `min` and none
    /// outside `canvas`. A side that is not dragged stays where it is.
    pub fn resized(self, sides: Sides, dx: f32, dy: f32, min: f32, canvas: (f32, f32)) -> Self {
        let (mut left, mut right) = (self.x, self.right());
        let (mut top, mut bottom) = (self.y, self.bottom());
        if sides.left {
            left = (left + dx).min(right - min).max(0.);
        }
        if sides.right {
            right = (right + dx).max(left + min).min(canvas.0.max(left + min));
        }
        if sides.top {
            top = (top + dy).min(bottom - min).max(0.);
        }
        if sides.bottom {
            bottom = (bottom + dy).max(top + min).min(canvas.1.max(top + min));
        }
        Self::new(left, top, right - left, bottom - top)
    }
}

/// Which sides of a rectangle a resize drags: a corner drags two, an edge one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sides {
    pub left: bool,
    pub right: bool,
    pub top: bool,
    pub bottom: bool,
}

impl Sides {
    pub const EAST: Self = Self::new(false, true, false, false);
    pub const WEST: Self = Self::new(true, false, false, false);
    pub const NORTH: Self = Self::new(false, false, true, false);
    pub const SOUTH: Self = Self::new(false, false, false, true);

    pub const fn new(left: bool, right: bool, top: bool, bottom: bool) -> Self {
        Self {
            left,
            right,
            top,
            bottom,
        }
    }

    /// Both sides of `self` and `other`, for a corner.
    pub const fn and(self, other: Self) -> Self {
        Self::new(
            self.left || other.left,
            self.right || other.right,
            self.top || other.top,
            self.bottom || other.bottom,
        )
    }

    /// Whether the drag changes the width.
    pub const fn wide(self) -> bool {
        self.left || self.right
    }

    /// Whether the drag changes the height.
    pub const fn tall(self) -> bool {
        self.top || self.bottom
    }
}

/// The edits an editor can step back through and forward again, oldest dropped past `cap`.
#[derive(Clone, Debug)]
pub struct History<T> {
    undo: Vec<T>,
    redo: Vec<T>,
    cap: usize,
}

impl<T> History<T> {
    pub fn new(cap: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            cap: cap.max(1),
        }
    }

    /// Remembers `before` as the state a new edit started from. A new edit ends the redo trail.
    pub fn record(&mut self, before: T) {
        self.undo.push(before);
        if self.undo.len() > self.cap {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Steps back: takes the state to restore and keeps `current` for redo.
    pub fn undo(&mut self, current: T) -> Option<T> {
        let back = self.undo.pop()?;
        self.redo.push(current);
        Some(back)
    }

    /// Steps forward again: takes the state to restore and keeps `current` for undo.
    pub fn redo(&mut self, current: T) -> Option<T> {
        let forward = self.redo.pop()?;
        self.undo.push(current);
        Some(forward)
    }

    /// The state an undo would restore, without taking it.
    pub fn peek_undo(&self) -> Option<&T> {
        self.undo.last()
    }

    /// The state a redo would restore, without taking it.
    pub fn peek_redo(&self) -> Option<&T> {
        self.redo.last()
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

impl<T> Default for History<T> {
    fn default() -> Self {
        Self::new(100)
    }
}

/// Where a floating widget stands: anchored to `anchor` of the canvas, with the widget's same
/// point `x` and `y` away from it as fractions of the canvas's width and height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spot {
    pub anchor: Anchor,
    pub x: f32,
    pub y: f32,
}

impl Spot {
    /// The spot of a widget drawn at `rect` on a canvas `canvas` (`w`, `h`) big, anchored to the
    /// canvas point nearest the widget's centre.
    pub fn from_rect(rect: Rect, canvas: (f32, f32)) -> Self {
        let (w, h) = (canvas.0.max(1.), canvas.1.max(1.));
        let (cx, cy) = rect.centre();
        let anchor = Anchor::nearest(cx / w, cy / h);
        let (fx, fy) = anchor.factors();
        let point_x = rect.x + rect.w * fx;
        let point_y = rect.y + rect.h * fy;
        Self {
            anchor,
            x: (point_x - w * fx) / w,
            y: (point_y - h * fy) / h,
        }
    }

    /// The top left corner, in pixels, of a widget `size` (`w`, `h`) big standing at this spot on
    /// a canvas `canvas` big.
    pub fn origin(&self, size: (f32, f32), canvas: (f32, f32)) -> (f32, f32) {
        let (fx, fy) = self.anchor.factors();
        let x = canvas.0 * fx + self.x * canvas.0 - size.0 * fx;
        let y = canvas.1 * fy + self.y * canvas.1 - size.1 * fy;
        (x, y)
    }

    /// The offset in pixels of the widget's anchor point from where it stands with no offset.
    pub fn offset(&self, canvas: (f32, f32)) -> (f32, f32) {
        (self.x * canvas.0, self.y * canvas.1)
    }
}

/// What a floating widget moves along with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hold {
    /// Not looked at yet: floated before widgets could be attached.
    #[default]
    New,
    /// Whichever element it was let go beside, if any.
    Auto,
    Player,
    Dock,
    /// The window alone.
    Free,
}

impl Hold {
    /// The choice after this one in the editor.
    pub fn next(self) -> Self {
        match self {
            Self::New | Self::Auto => Self::Player,
            Self::Player => Self::Dock,
            Self::Dock => Self::Free,
            Self::Free => Self::Auto,
        }
    }
}

/// An element that widgets attach to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Host {
    Player,
    Dock,
}

/// Where an attached widget stands from its host, in pixels. The point `edge` along the widget is
/// `x` away from the point `side` along the host, both from 0 at the left to 1 at the right, and
/// their middles are `y` apart. So a widget beside the host keeps its gap at any width of either.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tie {
    pub to: Host,
    pub side: f32,
    pub edge: f32,
    pub x: f32,
    pub y: f32,
}

/// How far from an element a widget still attaches to it by itself, across and down.
const REACH: (f32, f32) = (96., 64.);

impl Tie {
    /// Ties a widget drawn at `rect` to `host`.
    pub fn new(to: Host, rect: Rect, host: Rect) -> Self {
        let (cx, cy) = rect.centre();
        let along = (cx - host.x) / host.w.max(1.);
        let (side, edge) = match along {
            t if t < 0. => (0., 1.),
            t if t > 1. => (1., 0.),
            t if t < 1. / 3. => (0., 0.),
            t if t > 2. / 3. => (1., 1.),
            _ => (0.5, 0.5),
        };
        Self {
            to,
            side,
            edge,
            x: rect.x + rect.w * edge - host.x - host.w * side,
            y: cy - host.centre().1,
        }
    }

    /// Whether `rect` stands near enough to `host` to attach by itself.
    pub fn near(rect: Rect, host: Rect) -> bool {
        let across = (host.x - rect.right()).max(rect.x - host.right());
        let down = (host.y - rect.bottom()).max(rect.y - host.bottom());
        across <= REACH.0 && down <= REACH.1
    }

    /// The spot on a canvas `canvas` big that this tie gives while its host stands at `host`.
    pub fn spot(&self, host: Rect, canvas: (f32, f32)) -> Spot {
        let (w, h) = (canvas.0.max(1.), canvas.1.max(1.));
        Spot {
            anchor: Anchor::nearest(self.edge, 0.5),
            x: (host.x + host.w * self.side + self.x - w * self.edge) / w,
            y: (host.centre().1 + self.y - h / 2.) / h,
        }
    }

    /// The room a widget `size` big takes beside its host, left and right of it.
    pub fn beside(&self, size: (f32, f32), host_height: f32) -> (f32, f32) {
        if self.y.abs() >= (size.1 + host_height) / 2. {
            return (0., 0.);
        }
        match (self.side, self.edge) {
            (0., 1.) => ((size.0 - self.x).max(0.), 0.),
            (1., 0.) => (0., (size.0 + self.x).max(0.)),
            _ => (0., 0.),
        }
    }
}

/// What the listener chose for one widget.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placement {
    /// Whether the widget shows at all.
    pub visible: bool,
    /// Where it floats, or `None` to stand in its stock place.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spot: Option<Spot>,
    /// What it moves along with while it floats.
    pub hold: Hold,
    /// Where it stands from the element it is attached to. `spot` holds while there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tie: Option<Tie>,
    /// An explicit width in logical pixels, for widgets that can be resized.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<f32>,
    /// An explicit height in logical pixels, for widgets that can be resized both ways.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<f32>,
    /// A scale for shells that can scale their widgets; 1 draws it as designed.
    pub scale: f32,
    /// The stacking order among floating widgets: higher paints over lower.
    pub z: i32,
    /// How opaque the widget draws, 0.2 to 1.
    pub opacity: f32,
    /// Whether a floating widget gets a card behind it so it reads over the page.
    pub card: bool,
    /// Whether the editor leaves the widget where it is: no drag, resize or nudge.
    pub locked: bool,
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            visible: true,
            spot: None,
            hold: Hold::New,
            tie: None,
            w: None,
            h: None,
            scale: 1.,
            z: 0,
            opacity: 1.,
            card: true,
            locked: false,
        }
    }
}

/// The faintest a widget draws.
pub const OPACITY_MIN: f32 = 0.2;
/// The smallest a resized widget gets, in logical pixels.
pub const SIZE_MIN: f32 = 32.;

impl Placement {
    /// Whether the widget floats free of its stock place.
    pub fn floats(&self) -> bool {
        self.spot.is_some()
    }

    /// Whether the widget stands in its stock place and shows.
    pub fn native(&self) -> bool {
        self.visible && self.spot.is_none()
    }

    /// The opacity, kept in range.
    pub fn alpha(&self) -> f32 {
        self.opacity.clamp(OPACITY_MIN, 1.)
    }
}

/// Every widget of one scope, with the named presets the listener saved.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    /// What the listener chose per widget id. A widget missing here keeps its stock place.
    pub widgets: BTreeMap<String, Placement>,
    /// Saved layouts by name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub presets: BTreeMap<String, BTreeMap<String, Placement>>,
    /// The preset last applied or saved, shown in the switcher.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
}

impl Layout {
    /// The placement of `id`, the stock one until chosen.
    pub fn get(&self, id: &str) -> Placement {
        self.widgets.get(id).copied().unwrap_or_default()
    }

    /// Sets the placement of `id`. A stock placement is stored as no choice.
    pub fn set(&mut self, id: &str, placement: Placement) {
        if placement == Placement::default() {
            self.widgets.remove(id);
        } else {
            self.widgets.insert(id.to_owned(), placement);
        }
    }

    /// Changes the placement of `id` with `change`.
    pub fn update(&mut self, id: &str, change: impl FnOnce(&mut Placement)) {
        let mut placement = self.get(id);
        change(&mut placement);
        self.set(id, placement);
    }

    /// Shows or hides `id`.
    pub fn set_visible(&mut self, id: &str, visible: bool) {
        self.update(id, |placement| placement.visible = visible);
    }

    /// Locks or unlocks `id`.
    pub fn set_locked(&mut self, id: &str, locked: bool) {
        self.update(id, |placement| placement.locked = locked);
    }

    /// Puts `id` back in its stock place, keeping whether it shows and whether it is locked.
    pub fn dock(&mut self, id: &str) {
        self.update(id, |placement| {
            let (visible, locked) = (placement.visible, placement.locked);
            *placement = Placement {
                visible,
                locked,
                ..Placement::default()
            };
        });
    }

    /// The ids, among `ids`, that are hidden.
    pub fn hidden<'a>(&self, ids: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
        ids.into_iter().filter(|id| !self.get(id).visible).collect()
    }

    /// Raises `id` over every other floating widget.
    pub fn bring_front(&mut self, id: &str) {
        let top = self
            .widgets
            .iter()
            .filter(|(other, _)| other.as_str() != id)
            .map(|(_, placement)| placement.z)
            .max()
            .unwrap_or(0);
        self.update(id, |placement| placement.z = top + 1);
    }

    /// Lowers `id` under every other floating widget.
    pub fn send_back(&mut self, id: &str) {
        let bottom = self
            .widgets
            .iter()
            .filter(|(other, _)| other.as_str() != id)
            .map(|(_, placement)| placement.z)
            .min()
            .unwrap_or(0);
        self.update(id, |placement| placement.z = bottom - 1);
    }

    /// Whether every widget stands in its stock place.
    pub fn is_stock(&self) -> bool {
        self.widgets.is_empty()
    }

    /// Puts every widget back in its stock place. Presets stay.
    pub fn reset(&mut self) {
        self.widgets.clear();
        self.preset = None;
    }

    /// Saves the current placements as the preset `name`, replacing one of that name.
    pub fn save_preset(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        self.presets.insert(name.to_owned(), self.widgets.clone());
        self.preset = Some(name.to_owned());
    }

    /// Applies the preset `name`. An unknown name changes nothing.
    pub fn apply_preset(&mut self, name: &str) -> bool {
        let Some(widgets) = self.presets.get(name) else {
            return false;
        };
        self.widgets = widgets.clone();
        self.preset = Some(name.to_owned());
        true
    }

    /// Forgets the preset `name`.
    pub fn delete_preset(&mut self, name: &str) {
        self.presets.remove(name);
        if self.preset.as_deref() == Some(name) {
            self.preset = None;
        }
    }

    /// A name for a new preset that no saved one has yet: `base 1`, `base 2`, …
    pub fn fresh_name(&self, base: &str) -> String {
        (1..)
            .map(|n| format!("{base} {n}"))
            .find(|name| !self.presets.contains_key(name))
            .unwrap_or_else(|| base.to_owned())
    }
}

/// The `[freeform]` table: one layout per scope.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Freeform {
    pub scopes: BTreeMap<String, Layout>,
}

impl Freeform {
    /// The layout of `scope`, stock when never edited.
    pub fn layout(&self, scope: &str) -> Option<&Layout> {
        self.scopes.get(scope)
    }

    /// The layout of `scope` to change. One left stock with no presets is dropped, so the file
    /// keeps nothing for it.
    pub fn edit(&mut self, scope: &str, change: impl FnOnce(&mut Layout)) {
        let layout = self.scopes.entry(scope.to_owned()).or_default();
        change(layout);
        if *layout == Layout::default() {
            self.scopes.remove(scope);
        }
    }
}

/// Snaps a span from `start`, `len` long, to the nearest of `targets` within `threshold`, trying
/// its start, centre and end against each. Answers the new start and the target it snapped to.
pub fn snap_axis(start: f32, len: f32, targets: &[f32], threshold: f32) -> (f32, Option<f32>) {
    let mut best: Option<(f32, f32, f32)> = None;
    for &target in targets {
        for edge in [0., len / 2., len] {
            let distance = (start + edge - target).abs();
            if distance <= threshold && best.is_none_or(|(held, _, _)| distance < held) {
                best = Some((distance, target - edge, target));
            }
        }
    }
    match best {
        Some((_, start, target)) => (start, Some(target)),
        None => (start, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spot_reads_back_the_rect_it_was_made_from() {
        let canvas = (1200., 800.);
        for rect in [
            Rect::new(10., 10., 200., 40.),
            Rect::new(500., 380., 200., 40.),
            Rect::new(980., 750., 200., 40.),
            Rect::new(1000., 300., 120., 60.),
        ] {
            let spot = Spot::from_rect(rect, canvas);
            let (x, y) = spot.origin((rect.w, rect.h), canvas);
            assert!((x - rect.x).abs() < 0.01 && (y - rect.y).abs() < 0.01, "{rect:?}");
        }
    }

    #[test]
    fn a_widget_by_the_right_edge_stays_by_it_when_the_window_grows() {
        let rect = Rect::new(1180. - 100., 20., 100., 30.);
        let spot = Spot::from_rect(rect, (1200., 800.));
        assert_eq!(spot.anchor, Anchor::TopRight);
        let (x, _) = spot.origin((100., 30.), (1600., 800.));
        // 20 px from the edge in 1200 becomes 20 * 1600 / 1200 from it.
        assert!((1600. - (x + 100.) - 26.67).abs() < 0.1);
    }

    #[test]
    fn an_attached_widget_keeps_its_gap_when_the_host_moves_and_narrows() {
        let canvas = (1600., 900.);
        let host = Rect::new(400., 820., 800., 60.);
        for (rect, moved) in [
            (Rect::new(1212., 830., 100., 40.), 1012.),
            (Rect::new(288., 830., 100., 40.), 88.),
            (Rect::new(750., 770., 100., 40.), 550.),
        ] {
            assert!(Tie::near(rect, host));
            let tie = Tie::new(Host::Player, rect, host);
            let (x, y) = tie.spot(host, canvas).origin((rect.w, rect.h), canvas);
            assert!((x - rect.x).abs() < 0.01 && (y - rect.y).abs() < 0.01);
            let narrow = Rect::new(200., 820., 800., 60.);
            let (x, _) = tie.spot(narrow, canvas).origin((rect.w, rect.h), canvas);
            assert!((x - moved).abs() < 0.01, "{x} {moved}");
        }
        let tie = Tie::new(Host::Player, Rect::new(1212., 830., 100., 40.), host);
        assert_eq!(tie.beside((100., 40.), 60.), (0., 112.));
        let (x, _) = tie
            .spot(Rect::new(300., 820., 500., 60.), canvas)
            .origin((100., 40.), canvas);
        assert!((x - 812.).abs() < 0.01);
        assert!(!Tie::near(Rect::new(1400., 100., 100., 40.), host));
    }

    #[test]
    fn stock_placements_are_not_stored() {
        let mut layout = Layout::default();
        layout.set_visible("dock", false);
        assert!(!layout.is_stock());
        layout.set_visible("dock", true);
        assert!(layout.is_stock());
    }

    #[test]
    fn docking_keeps_visibility_and_drops_the_rest() {
        let mut layout = Layout::default();
        layout.update("volume", |p| {
            p.spot = Some(Spot::default());
            p.w = Some(200.);
        });
        layout.dock("volume");
        assert!(layout.is_stock());
    }

    #[test]
    fn presets_round_trip() {
        let mut layout = Layout::default();
        layout.set_visible("dock", false);
        layout.save_preset("Bare");
        layout.reset();
        assert!(layout.widgets.is_empty());
        assert!(layout.apply_preset("Bare"));
        assert!(!layout.get("dock").visible);
        assert_eq!(layout.fresh_name("Layout"), "Layout 1");
        layout.save_preset("Layout 1");
        assert_eq!(layout.fresh_name("Layout"), "Layout 2");
    }

    #[test]
    fn z_order_moves_to_either_end() {
        let mut layout = Layout::default();
        layout.update("a", |p| p.z = 3);
        layout.update("b", |p| p.z = -2);
        layout.bring_front("c");
        assert_eq!(layout.get("c").z, 4);
        layout.send_back("c");
        assert_eq!(layout.get("c").z, -3);
    }

    #[test]
    fn snapping_picks_the_closest_edge() {
        let (start, target) = snap_axis(97., 50., &[0., 100., 600.], 6.);
        assert_eq!((start, target), (100., Some(100.)));
        let (start, target) = snap_axis(270., 50., &[300.], 6.);
        assert_eq!((start, target), (275., Some(300.)));
        let (start, target) = snap_axis(200., 50., &[0.], 6.);
        assert_eq!((start, target), (200., None));
    }

    #[test]
    fn resizing_keeps_the_minimum_and_stays_in_the_window() {
        let canvas = (400., 300.);
        let rect = Rect::new(100., 100., 100., 50.);
        let grown = rect.resized(Sides::EAST.and(Sides::SOUTH), 500., 500., 32., canvas);
        assert_eq!((grown.right(), grown.bottom()), (400., 300.));
        let squeezed = rect.resized(Sides::WEST, 500., 0., 32., canvas);
        assert_eq!((squeezed.x, squeezed.w, squeezed.right()), (168., 32., 200.));
        let pulled = rect.resized(Sides::WEST.and(Sides::NORTH), -500., -500., 32., canvas);
        assert_eq!((pulled.x, pulled.y, pulled.right(), pulled.bottom()), (0., 0., 200., 150.));
        let untouched = rect.resized(Sides::EAST, 20., 90., 32., canvas);
        assert_eq!((untouched.y, untouched.h, untouched.w), (100., 50., 120.));
    }

    #[test]
    fn history_steps_back_and_forward_and_forgets_the_trail_on_a_new_edit() {
        let mut history = History::new(2);
        history.record(1);
        history.record(2);
        history.record(3);
        // The oldest of three is gone.
        assert_eq!(history.undo(4), Some(3));
        assert_eq!(history.undo(3), Some(2));
        assert_eq!(history.undo(2), None);
        assert_eq!(history.redo(2), Some(3));
        history.record(9);
        assert!(!history.can_redo() && history.can_undo());
    }

    #[test]
    fn a_locked_widget_stays_locked_when_docked_and_old_files_still_read() {
        let mut layout = Layout::default();
        layout.update("volume", |p| p.spot = Some(Spot::default()));
        layout.set_locked("volume", true);
        layout.dock("volume");
        assert!(layout.get("volume").locked && !layout.get("volume").floats());
        let old: Placement = serde_json::from_str(r#"{"visible":false}"#).unwrap();
        assert!(!old.locked && !old.visible);
    }

    #[test]
    fn the_table_reads_back() {
        let mut freeform = Freeform::default();
        freeform.edit("main", |layout| {
            layout.update("player-transport", |p| {
                p.spot = Some(Spot {
                    anchor: Anchor::TopLeft,
                    x: 0.01,
                    y: 0.02,
                })
            })
        });
        let text = serde_json::to_string(&freeform).unwrap();
        let back: Freeform = serde_json::from_str(&text).unwrap();
        assert_eq!(back, freeform);
        freeform.edit("main", |layout| layout.reset());
        assert!(freeform.scopes.is_empty());
    }
}
