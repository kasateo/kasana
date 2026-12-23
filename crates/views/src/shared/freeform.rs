//! Freeform layout canvas: any widget of a window can float anywhere, be hidden, resized and
//! stacked. Custom (fork).
//!
//! The model lives in `state::freeform` (persisted under `[freeform]` in `settings.toml`, one
//! layout per *scope*). This module draws and edits it. Public API, kept stable for every shell
//! that reuses it (the workspace and the fullscreen shell):
//!
//! - [`install`]: once per app (idempotent). Sets up the edit state, the measured bounds and the
//!   key handling (arrows nudge the selected widget, Shift for 10 px; Ctrl+Z / Ctrl+Y or
//!   Ctrl+Shift+Z undo and redo; Delete hides the selected widget). Keys act only while
//!   [`state::EditMode`] is on and no text field has focus. Escape is left to the root, which
//!   turns edit mode off.
//! - [`Spec`]: a widget a scope offers: id, Fluent label key, whether it resizes, the width it
//!   takes once floating and whether it draws its own surface (no card behind it).
//! - [`placement`] / [`native`] / [`floats`] / [`shown`]: what a host needs to decide where to draw
//!   a widget. These read the live drag preview, so hosts follow a drag frame by frame. A host
//!   must `cx.observe_global::<FreeEdit>(…)` (plus the settings) to redraw on a change.
//! - [`mark`] / [`recorder`]: record where a widget drawn in its native place stands, so the
//!   editor can outline it and start a drag from there. `mark` wraps an element only while edit
//!   mode is on, so the stock layout is untouched otherwise.
//! - [`float`]: draws a floating widget at its spot, pinned to the window's origin and deferred
//!   over the page, with its card, size and opacity. Answers `None` when it does not float.
//! - [`chrome`]: the editor overlay of a scope while edit mode is on: outlines, a drag chip per
//!   widget (drag moves, click selects), a resize handle on the selected floating widget, snap
//!   guides (window edges, centre lines, other widgets; hold Alt to place freely) and the
//!   window-wide drag tracking.
//! - [`commit`], [`undo`], [`redo`], [`select`], [`selected`], [`begin_shelf_drag`]: edits for
//!   edit bars. Every change through [`commit`] can be undone.
//!
//! - [`set_hosts`]: where the elements stand that floating widgets attach to, so one let go beside
//!   the player bar moves along with it.
//!
//! Coordinates are the window's: a scope's canvas is the whole window.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, CursorStyle, DispatchPhase, Element, ElementId,
    EntityId, Global, GlobalElementId, InspectorElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Position, SharedString, Style, Window, canvas, deferred, div, px,
    svg,
};
use state::freeform::{History, Sides};
use state::{EditMode, FreeHold, FreeHost, FreeLayout, FreePlacement, FreeRect, FreeSpot, FreeTie, Kasana, Outcome, Toast, Toasts};
use ui::ActiveTheme as _;

/// How a widget can be resized once it floats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Resize {
    None,
    Width,
    Both,
}

/// A widget a scope offers to the editor.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spec {
    /// Stable id, the key in `settings.toml`.
    pub id: &'static str,
    /// The Fluent key naming the widget.
    pub label: &'static str,
    pub resize: Resize,
    /// The width the widget takes once it floats, until resized. `None` sizes it to its content.
    pub width: Option<f32>,
    /// Whether the widget draws its own surface, so a floating one gets no card behind it.
    pub surface: bool,
    /// Whether the widget holds other widgets of the scope; its chip stands higher so the two
    /// never cover each other.
    pub container: bool,
    /// The widget whose native place holds this one's native place, if any. A hidden parent
    /// hides its native children too, so the editor leaves them out.
    pub parent: Option<&'static str>,
}

impl Spec {
    pub const fn new(id: &'static str, label: &'static str) -> Self {
        Self {
            id,
            label,
            resize: Resize::None,
            width: None,
            surface: false,
            container: false,
            parent: None,
        }
    }

    pub const fn within(mut self, parent: &'static str) -> Self {
        self.parent = Some(parent);
        self
    }

    pub const fn resize(mut self, resize: Resize, width: f32) -> Self {
        self.resize = resize;
        self.width = Some(width);
        self
    }

    pub const fn surface(mut self) -> Self {
        self.surface = true;
        self
    }

    pub const fn container(mut self) -> Self {
        self.container = true;
        self
    }
}

/// The main window's widgets.
pub(crate) mod main {
    use super::{Resize, Spec};

    pub(crate) const SCOPE: &str = "main";
    pub(crate) const DOCK: &str = "dock";
    pub(crate) const DOCK_MAIN: &str = "dock-main";
    pub(crate) const DOCK_LIBRARY: &str = "dock-library";
    pub(crate) const PLAYER: &str = "player";
    pub(crate) const NOW: &str = "player-now";
    pub(crate) const TRANSPORT: &str = "player-transport";
    pub(crate) const TIMELINE: &str = "player-timeline";
    pub(crate) const VOLUME: &str = "player-volume";
    pub(crate) const TOOLS: &str = "player-tools";
    pub(crate) const END: &str = "player-end";
    pub(crate) const TITLE_START: &str = "title-start";
    pub(crate) const TITLE_CENTER: &str = "title-center";
    pub(crate) const TITLE_END: &str = "title-end";

    pub(crate) const WIDGETS: &[Spec] = &[
        Spec::new(DOCK, "free-dock").surface().container(),
        Spec::new(DOCK_MAIN, "free-dock-main").within(DOCK),
        Spec::new(DOCK_LIBRARY, "free-dock-library").within(DOCK),
        Spec::new(PLAYER, "free-player")
            .resize(Resize::Width, 720.)
            .surface()
            .container(),
        Spec::new(NOW, "free-player-now").resize(Resize::Width, 280.).within(PLAYER),
        Spec::new(TRANSPORT, "free-player-transport").within(PLAYER),
        Spec::new(TIMELINE, "free-player-timeline").resize(Resize::Width, 360.).within(PLAYER),
        Spec::new(VOLUME, "free-player-volume").resize(Resize::Width, 150.).within(PLAYER),
        Spec::new(TOOLS, "free-player-tools").within(PLAYER),
        Spec::new(END, "free-player-end").within(PLAYER),
        Spec::new(TITLE_START, "free-title-start"),
        Spec::new(TITLE_CENTER, "free-title-center").resize(Resize::Width, 320.),
        Spec::new(TITLE_END, "free-title-end"),
    ];
}

/// How near in pixels an edge has to come to a guide to snap to it.
const SNAP: f32 = 6.;
/// The inset from the window's edges that is a guide of its own.
const MARGIN: f32 = 12.;
/// How far the pointer travels before a press on a chip becomes a drag.
const DRAG_START: f32 = 3.;
/// The deferred layers: floating widgets under menus, the editor over them, the edit bar (5)
/// over all of it.
const FLOAT_LAYER: usize = 0;
const CHROME_LAYER: usize = 1;
/// The drag chip's height and the resize handle's side.
const CHIP: f32 = 18.;
const HANDLE: f32 = 10.;
/// How long "Reset all" waits for its confirming second click.
const CONFIRM: Duration = Duration::from_secs(4);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Move,
    Resize(Sides),
}

#[derive(Clone, Copy)]
struct Drag {
    scope: &'static str,
    spec: Spec,
    kind: Kind,
    mouse: Point<Pixels>,
    rect: FreeRect,
    base: FreePlacement,
    moved: bool,
    shelf: bool,
}

/// The editor's state: what is selected, the drag going on with its live preview, the snap
/// guides and the undo history. A gpui global; observe it to follow edits.
#[derive(Default)]
pub(crate) struct FreeEdit {
    selected: Option<(&'static str, Spec)>,
    drag: Option<Drag>,
    preview: Option<(&'static str, &'static str, FreePlacement)>,
    /// Vertical guides at these x, horizontal ones at these y.
    guides: (Vec<f32>, Vec<f32>),
    history: History<(&'static str, FreeLayout)>,
    /// Where the widget being dragged stands in the live preview, so its outline never trails
    /// the pointer by the frame the widget itself needs to be measured again.
    live: Option<(&'static str, &'static str, FreeRect)>,
    /// When "Reset all" was pressed once and waits to be confirmed.
    reset_armed: Option<(&'static str, Instant)>,
    /// The specs of each scope, for the keys.
    scopes: HashMap<&'static str, &'static [Spec]>,
    /// The view that draws each scope's editor, notified when a widget moves under it.
    hosts: HashMap<&'static str, EntityId>,
    /// Whether the edit bar stands at the foot of the window rather than its top.
    pub(crate) bar_low: bool,
}

impl Global for FreeEdit {}

/// Where each widget stood when last drawn, in window coordinates. Written while painting, so it
/// is kept apart from [`FreeEdit`] and never wakes an observer.
#[derive(Default)]
struct Measured(RefCell<HashMap<(&'static str, &'static str), Bounds<Pixels>>>);

impl Global for Measured {}

/// Where the elements stand that widgets of the main window attach to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Hosts {
    pub player: Option<FreeRect>,
    pub dock: Option<FreeRect>,
}

impl Global for Hosts {}

impl Hosts {
    fn get(&self, host: FreeHost) -> Option<FreeRect> {
        match host {
            FreeHost::Player => self.player,
            FreeHost::Dock => self.dock,
        }
    }
}

/// Whether `id` can move along with `host`. The title bar's widgets keep to the window, since
/// another view draws them, and the player bar and the dock never hold themselves.
pub(crate) fn attaches(id: &str, host: FreeHost) -> bool {
    match id {
        main::PLAYER | main::TITLE_START | main::TITLE_CENTER | main::TITLE_END => false,
        main::DOCK => host == FreeHost::Player,
        _ => true,
    }
}

/// Publishes where the hosts stand this frame, before anything attached to them is drawn.
/// Answers whether they moved.
pub(crate) fn set_hosts(hosts: Hosts, cx: &mut App) -> bool {
    if cx.try_global::<Hosts>() == Some(&hosts) {
        return false;
    }
    cx.set_global(hosts);
    true
}

/// How `id`, drawn at `rect`, is attached under the choice `hold`.
fn tie(id: &str, hold: FreeHold, rect: FreeRect, hosts: &Hosts) -> Option<FreeTie> {
    let to = |host: FreeHost, far: bool| {
        let stood = hosts.get(host).filter(|_| attaches(id, host))?;
        (far || FreeTie::near(rect, stood)).then(|| FreeTie::new(host, rect, stood))
    };
    match hold {
        FreeHold::New | FreeHold::Auto => {
            to(FreeHost::Player, false).or_else(|| to(FreeHost::Dock, false))
        }
        FreeHold::Player => to(FreeHost::Player, true),
        FreeHold::Dock => to(FreeHost::Dock, true),
        FreeHold::Free => None,
    }
}

/// `placement` of `id`, attached anew where it was let go at `rect`.
fn attached(
    scope: &str,
    id: &str,
    mut placement: FreePlacement,
    rect: FreeRect,
    cx: &App,
) -> FreePlacement {
    if scope == main::SCOPE {
        if placement.hold == FreeHold::New {
            placement.hold = FreeHold::Auto;
        }
        let hosts = cx.try_global::<Hosts>().copied().unwrap_or_default();
        placement.tie = tie(id, placement.hold, rect, &hosts);
    }
    placement
}

/// Where `id` stands: beside the element it is attached to while that one shows, or else where
/// it was put on the window.
fn stands(placement: &FreePlacement, canvas: (f32, f32), cx: &App) -> Option<FreeSpot> {
    let spot = placement.spot?;
    let tied = placement.tie.and_then(|tie| {
        let host = cx.try_global::<Hosts>()?.get(tie.to)?;
        Some(tie.spot(host, canvas))
    });
    Some(tied.unwrap_or(spot))
}

/// What the selected widget moves along with, for the edit bar.
pub(crate) fn set_hold(
    scope: &'static str,
    id: &'static str,
    hold: FreeHold,
    window: &Window,
    cx: &mut App,
) {
    let Some(bounds) = measured(scope, id, cx) else {
        return;
    };
    let mut next = placement(scope, id, cx);
    next.hold = hold;
    let rect = rect(bounds);
    // Let go of its host, the widget stays where it is seen.
    next.spot = Some(FreeSpot::from_rect(rect, canvas_size(window)));
    let next = attached(scope, id, next, rect, cx);
    commit(scope, cx, |layout| layout.set(id, next));
}

/// Attaches the widgets floated before that was possible to what they were put beside. `home` is
/// where the hosts stand with the right panel closed, as they did when most were placed.
pub(crate) fn adopt(home: Hosts, now: Hosts, window: &Window, cx: &mut App) {
    let canvas = canvas_size(window);
    let mut found = Vec::new();
    for spec in main::WIDGETS {
        let held = placement(main::SCOPE, spec.id, cx);
        let Some(spot) = held.spot.filter(|_| held.hold == FreeHold::New && held.visible) else {
            continue;
        };
        let Some(bounds) = measured(main::SCOPE, spec.id, cx) else {
            continue;
        };
        let size = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let (x, y) = spot.origin(size, canvas);
        let rect = FreeRect::new(x, y, size.0, size.1).kept_in(canvas);
        let tied = tie(spec.id, FreeHold::Auto, rect, &home)
            .or_else(|| tie(spec.id, FreeHold::Auto, rect, &now));
        found.push((spec.id, tied));
    }
    if found.is_empty() || EditMode::is_on(cx) {
        return;
    }
    cx.defer(move |cx| {
        let settings = Kasana::global(cx).settings.clone();
        settings.update(cx, |settings, cx| {
            settings.edit_freeform(
                main::SCOPE,
                |layout| {
                    for (id, tied) in found {
                        layout.update(id, |placement| {
                            placement.hold = FreeHold::Auto;
                            placement.tie = tied;
                        });
                    }
                },
                cx,
            )
        });
    });
}

/// The room the widgets attached beside the player bar take, left and right of it.
pub(crate) fn beside_player(height: Pixels, cx: &App) -> (Pixels, Pixels) {
    let mut room = (0f32, 0f32);
    for spec in main::WIDGETS {
        let held = placement(main::SCOPE, spec.id, cx);
        if let Some(tie) = held.tie.filter(|tie| tie.to == FreeHost::Player)
            && held.visible
            && held.floats()
            && let Some(bounds) = measured(main::SCOPE, spec.id, cx)
        {
            let size = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let (left, right) = tie.beside(size, f32::from(height));
            room = (room.0.max(left), room.1.max(right));
        }
    }
    (px(room.0), px(room.1))
}

/// Where the widget `id` of the main window was last drawn, for a host that is itself a widget.
pub(crate) fn drawn(id: &'static str, cx: &App) -> Option<FreeRect> {
    measured(main::SCOPE, id, cx).map(rect)
}

/// Sets up the editor once.
pub(crate) fn install(cx: &mut App) {
    if cx.try_global::<FreeEdit>().is_some() {
        return;
    }
    cx.set_global(FreeEdit::default());
    cx.set_global(Measured::default());
    cx.observe_global::<EditMode>(|cx| {
        if !EditMode::is_on(cx) {
            let edit = cx.global_mut::<FreeEdit>();
            edit.selected = None;
            edit.drag = None;
            edit.preview = None;
            edit.live = None;
            edit.reset_armed = None;
            edit.guides = Default::default();
        }
    })
    .detach();
    cx.intercept_keystrokes(|event, window, cx| {
        if !EditMode::is_on(cx) {
            return;
        }
        let typing = window
            .context_stack()
            .iter()
            .any(|context| context.contains(ui::INPUT_CONTEXT));
        if typing {
            return;
        }
        let keystroke = &event.keystroke;
        let mods = keystroke.modifiers;
        let command = mods.control || mods.platform;
        let handled = match keystroke.key.as_str() {
            "z" if command && mods.shift => redo(cx),
            "z" if command => undo(cx),
            "y" if command => redo(cx),
            "left" | "right" | "up" | "down" if !command => {
                let step = if mods.shift { 10. } else { 1. };
                let (dx, dy) = match keystroke.key.as_str() {
                    "left" => (-step, 0.),
                    "right" => (step, 0.),
                    "up" => (0., -step),
                    _ => (0., step),
                };
                nudge(dx, dy, window, cx)
            }
            "delete" | "backspace" if !command => match selected(cx) {
                Some((scope, spec)) => {
                    commit(scope, cx, |layout| layout.set_visible(spec.id, false));
                    select(None, cx);
                    true
                }
                None => false,
            },
            _ => false,
        };
        if handled {
            cx.stop_propagation();
        }
    })
    .detach();
}

fn edit(cx: &App) -> Option<&FreeEdit> {
    cx.try_global::<FreeEdit>()
}

/// The placement of `id` in `scope`, following a drag that moves it.
pub(crate) fn placement(scope: &str, id: &str, cx: &App) -> FreePlacement {
    if let Some((held_scope, held_id, preview)) = edit(cx).and_then(|edit| edit.preview)
        && held_scope == scope
        && held_id == id
    {
        return preview;
    }
    let settings = Kasana::global(cx).settings.read(cx);
    settings
        .freeform()
        .layout(scope)
        .map(|layout| layout.get(id))
        .unwrap_or_default()
}

/// Whether `id` shows in its native place.
pub(crate) fn native(scope: &str, id: &str, cx: &App) -> bool {
    placement(scope, id, cx).native()
}

/// Whether `id` floats on the canvas and shows.
pub(crate) fn floats(scope: &str, id: &str, cx: &App) -> bool {
    let placement = placement(scope, id, cx);
    placement.visible && placement.floats()
}

/// Whether `id` shows at all.
pub(crate) fn shown(scope: &str, id: &str, cx: &App) -> bool {
    placement(scope, id, cx).visible
}

/// The widget selected in the editor and its scope.
pub(crate) fn selected(cx: &App) -> Option<(&'static str, Spec)> {
    edit(cx).and_then(|edit| edit.selected)
}

/// Selects a widget, or nothing.
pub(crate) fn select(selection: Option<(&'static str, Spec)>, cx: &mut App) {
    if cx.try_global::<FreeEdit>().is_none() {
        return;
    }
    let same = match (selected(cx), selection) {
        (Some((a, x)), Some((b, y))) => a == b && x.id == y.id,
        (None, None) => true,
        _ => false,
    };
    if !same {
        cx.global_mut::<FreeEdit>().selected = selection;
    }
}

/// Whether there is an edit to undo, and one to redo.
pub(crate) fn history(cx: &App) -> (bool, bool) {
    edit(cx).map_or((false, false), |edit| {
        (edit.history.can_undo(), edit.history.can_redo())
    })
}

/// Changes the layout of `scope` with `change`, saved and undoable.
pub(crate) fn commit(scope: &'static str, cx: &mut App, change: impl FnOnce(&mut FreeLayout)) {
    let settings = Kasana::global(cx).settings.clone();
    let before = settings.read(cx).free_layout(scope);
    let mut after = before.clone();
    change(&mut after);
    if after == before {
        return;
    }
    if cx.try_global::<FreeEdit>().is_some() {
        let edit = cx.global_mut::<FreeEdit>();
        edit.history.record((scope, before));
    }
    settings.update(cx, |settings, cx| {
        settings.edit_freeform(scope, |layout| *layout = after, cx)
    });
}

/// Steps back one edit. Answers whether there was one.
pub(crate) fn undo(cx: &mut App) -> bool {
    step(cx, true)
}

/// Steps forward one undone edit. Answers whether there was one.
pub(crate) fn redo(cx: &mut App) -> bool {
    step(cx, false)
}

fn step(cx: &mut App, back: bool) -> bool {
    if cx.try_global::<FreeEdit>().is_none() {
        return false;
    }
    let settings = Kasana::global(cx).settings.clone();
    // The scope to restore is only known once the history is asked, so the current layout of
    // the scope it names is handed over through a second read.
    let next = {
        let edit = cx.global_mut::<FreeEdit>();
        let peek = match back {
            true => edit.history.peek_undo(),
            false => edit.history.peek_redo(),
        };
        peek.map(|(scope, _)| *scope)
    };
    let Some(scope) = next else {
        return false;
    };
    let current = settings.read(cx).free_layout(scope);
    let edit = cx.global_mut::<FreeEdit>();
    let popped = match back {
        true => edit.history.undo((scope, current)),
        false => edit.history.redo((scope, current)),
    };
    let Some((scope, layout)) = popped else {
        return false;
    };
    settings.update(cx, |settings, cx| {
        settings.edit_freeform(scope, |held| *held = layout, cx)
    });
    true
}

/// Where `id` was last drawn.
fn measured(scope: &'static str, id: &'static str, cx: &App) -> Option<Bounds<Pixels>> {
    cx.try_global::<Measured>()
        .and_then(|measured| measured.0.borrow().get(&(scope, id)).copied())
}

fn rect(bounds: Bounds<Pixels>) -> FreeRect {
    FreeRect::new(
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
    )
}

fn canvas_size(window: &Window) -> (f32, f32) {
    let size = window.viewport_size();
    (f32::from(size.width), f32::from(size.height))
}

/// An empty element, absolutely filling its parent, that records where `id` stands each time it
/// is painted. The parent must be `relative`.
pub(crate) fn recorder(scope: &'static str, id: &'static str) -> impl IntoElement {
    canvas(
        move |bounds, _, cx| {
            let Some(measured) = cx.try_global::<Measured>() else {
                return;
            };
            let changed = {
                let mut map = measured.0.borrow_mut();
                let before = map.insert((scope, id), bounds);
                before.is_none_or(|before| {
                    (before.origin.x - bounds.origin.x).abs() > px(0.5)
                        || (before.origin.y - bounds.origin.y).abs() > px(0.5)
                        || (before.size.width - bounds.size.width).abs() > px(0.5)
                        || (before.size.height - bounds.size.height).abs() > px(0.5)
                })
            };
            // The editor draws from what was recorded, so it is told when a widget moved.
            if changed
                && EditMode::is_on(cx)
                && let Some(host) = edit(cx).and_then(|edit| edit.hosts.get(scope).copied())
            {
                cx.notify(host);
            }
        },
        |_, _, _, _| {},
    )
    .absolute()
    .size_full()
}

/// Drops what was recorded of `id`, for a host that stopped drawing it in its native place for
/// a reason the model does not know of, such as a group left empty.
pub(crate) fn forget(scope: &'static str, id: &'static str, cx: &App) {
    if let Some(measured) = cx.try_global::<Measured>() {
        measured.0.borrow_mut().remove(&(scope, id));
    }
}

/// Records where the edit bar stands, so a click on it is not a click on empty ground. Put it in
/// the bar, which must be `relative`.
pub(crate) fn bar_recorder() -> impl IntoElement {
    recorder("edit", "bar")
}

/// Tells the listener something about the layout, such as a layout saved.
pub(crate) fn toast(key: &'static str, name: Option<String>, cx: &mut App) {
    let toast = Toast::new(Outcome::Done, key);
    let toast = match name {
        Some(name) => toast.name(name),
        None => toast,
    };
    Toasts::post(toast, cx);
}

/// Whether "Reset all" of `scope` has been pressed once and still waits for its second click.
pub(crate) fn reset_armed(scope: &str, cx: &App) -> bool {
    edit(cx)
        .and_then(|edit| edit.reset_armed)
        .is_some_and(|(held, at)| held == scope && at.elapsed() < CONFIRM)
}

/// The press of "Reset all": the first arms it, the second within a few seconds runs `reset`
/// (which should put the layout back, as one undoable edit) and says so.
pub(crate) fn reset_all(scope: &'static str, cx: &mut App, reset: impl FnOnce(&mut App)) {
    if cx.try_global::<FreeEdit>().is_none() {
        return;
    }
    if reset_armed(scope, cx) {
        cx.global_mut::<FreeEdit>().reset_armed = None;
        reset(cx);
        select(None, cx);
        toast("toast-free-reset", None, cx);
        return;
    }
    cx.global_mut::<FreeEdit>().reset_armed = Some((scope, Instant::now()));
    cx.spawn(async move |cx| {
        cx.background_executor().timer(CONFIRM).await;
        cx.update(|cx| {
            if cx.try_global::<FreeEdit>().is_some() {
                let edit = cx.global_mut::<FreeEdit>();
                if edit.reset_armed.is_some_and(|(_, at)| at.elapsed() >= CONFIRM) {
                    edit.reset_armed = None;
                }
            }
        });
    })
    .detach();
}

/// Whether the editor should outline `spec`: it shows, and if it stands in its native place,
/// the widget holding that place shows too.
fn outlined(scope: &'static str, spec: &Spec, cx: &App) -> bool {
    let placement = placement(scope, spec.id, cx);
    if !placement.visible {
        return false;
    }
    match (placement.floats(), spec.parent) {
        (false, Some(parent)) => shown(scope, parent, cx),
        _ => true,
    }
}

/// `element` with a [`recorder`] while edit mode is on, and untouched otherwise. `wide` makes the
/// wrapper take the whole width, for a widget that stretches.
pub(crate) fn mark(
    scope: &'static str,
    id: &'static str,
    element: AnyElement,
    wide: bool,
    cx: &App,
) -> AnyElement {
    if !EditMode::is_on(cx) {
        return element;
    }
    div()
        .relative()
        .flex()
        .items_center()
        .map(|this| match wide {
            true => this.w_full().min_w_0(),
            false => this.flex_none(),
        })
        .child(element)
        .child(recorder(scope, id))
        .into_any_element()
}

/// Draws `element`, the widget `spec`, where it floats in `scope`, or `None` while it stands in
/// its native place or is hidden. Floating widgets of one host should be passed in z order, see
/// [`by_z`].
pub(crate) fn float(
    scope: &'static str,
    spec: &Spec,
    element: impl IntoElement,
    window: &Window,
    cx: &App,
) -> Option<AnyElement> {
    let placement = placement(scope, spec.id, cx);
    if !placement.visible {
        return None;
    }
    let theme = *cx.theme();
    let canvas = canvas_size(window);
    let spot = stands(&placement, canvas, cx)?;
    let (fx, fy) = spot.anchor.factors();
    let (mut dx, mut dy) = spot.offset(canvas);
    // Keep it inside the window as last measured, so a narrowed window never loses it.
    if let Some(bounds) = measured(scope, spec.id, cx) {
        let size = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let (x, y) = spot.origin(size, canvas);
        let kept = FreeRect::new(x, y, size.0, size.1).kept_in(canvas);
        dx += kept.x - x;
        dy += kept.y - y;
    }
    let width = placement
        .w
        .or(spec.width)
        .filter(|_| spec.resize != Resize::None || placement.w.is_some());
    let height = placement.h.filter(|_| spec.resize == Resize::Both);
    let card = placement.card && !spec.surface;
    let pad = theme.metrics.pad / 2.;
    let body = div()
        .id(SharedString::from(format!("free-{scope}-{}", spec.id)))
        .relative()
        .left(px(dx))
        .top(px(dy))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .when_some(width, |this, width| this.w(px(width)))
        .when_some(height, |this, height| this.h(px(height)))
        .when(card, |this| {
            this.p(pad)
                .rounded(theme.radius + pad)
                .bg(theme.sidebar)
                .border_1()
                .border_color(theme.border)
                .shadow_md()
        })
        .when(placement.alpha() < 1., |this| this.opacity(placement.alpha()))
        .occlude()
        .child(element)
        .child(recorder(scope, spec.id));
    let strip = div()
        .absolute()
        .inset_0()
        .flex()
        .map(|this| match fx {
            x if x < 0.25 => this.justify_start(),
            x if x > 0.75 => this.justify_end(),
            _ => this.justify_center(),
        })
        .map(|this| match fy {
            y if y < 0.25 => this.items_start(),
            y if y > 0.75 => this.items_end(),
            _ => this.items_center(),
        })
        .child(body);
    Some(pinned(strip.into_any_element(), FLOAT_LAYER, window))
}

/// The specs of `ids`, sorted by z order in `scope`, lowest first, so floats paint in order.
pub(crate) fn by_z(scope: &'static str, specs: &mut [Spec], cx: &App) {
    specs.sort_by_key(|spec| placement(scope, spec.id, cx).z);
}

/// `child` laid out over the whole window from its origin and deferred at `priority`.
fn pinned(child: AnyElement, priority: usize, window: &Window) -> AnyElement {
    let size = window.viewport_size();
    deferred(Pinned {
        child: div()
            .w(size.width)
            .h(size.height)
            .child(child)
            .into_any_element(),
    })
    .with_priority(priority)
    .into_any_element()
}

/// Starts a drag on `spec`, or a resize.
fn begin(
    scope: &'static str,
    spec: Spec,
    kind: Kind,
    mouse: Point<Pixels>,
    shelf: bool,
    cx: &mut App,
) {
    let base = placement(scope, spec.id, cx);
    if base.locked && !shelf {
        // A locked widget only gets selected, so it can be unlocked from the bar.
        cx.global_mut::<FreeEdit>().selected = Some((scope, spec));
        return;
    }
    let rect = match measured(scope, spec.id, cx) {
        Some(bounds) if !shelf => rect(bounds),
        known => {
            // A hidden widget taken off the shelf lands centred under the pointer, as big as
            // it was last seen.
            let (w, h) = known.map_or((spec.width.unwrap_or(160.), 44.), |bounds| {
                (f32::from(bounds.size.width), f32::from(bounds.size.height))
            });
            FreeRect::new(f32::from(mouse.x) - w / 2., f32::from(mouse.y) - h / 2., w, h)
        }
    };
    // A widget that resizes keeps the width it had in its bar once it floats.
    let mut base = base;
    if spec.resize != Resize::None && base.w.is_none() && !shelf && !base.floats() {
        base.w = Some(rect.w);
    }
    let edit = cx.global_mut::<FreeEdit>();
    edit.selected = Some((scope, spec));
    edit.drag = Some(Drag {
        scope,
        spec,
        kind,
        mouse,
        rect,
        base,
        moved: false,
        shelf,
    });
    edit.preview = None;
    edit.live = None;
}

/// Takes a hidden widget off an edit bar's shelf: a click shows it where it belongs, a drag
/// floats it where it is let go.
pub(crate) fn begin_shelf_drag(
    scope: &'static str,
    spec: Spec,
    mouse: Point<Pixels>,
    cx: &mut App,
) {
    if cx.try_global::<FreeEdit>().is_some() {
        begin(scope, spec, Kind::Move, mouse, true, cx);
    }
}

/// Starts moving `spec` from a press on the widget itself rather than its chip, for hosts that
/// cover their widgets with a grab surface in edit mode (the fullscreen player). Added for it.
pub(crate) fn begin_drag(scope: &'static str, spec: Spec, mouse: Point<Pixels>, cx: &mut App) {
    if cx.try_global::<FreeEdit>().is_some() {
        begin(scope, spec, Kind::Move, mouse, false, cx);
    }
}

fn drag_to(position: Point<Pixels>, free: bool, window: &Window, cx: &mut App) {
    let Some(mut drag) = edit(cx).and_then(|edit| edit.drag) else {
        return;
    };
    let dx = f32::from(position.x - drag.mouse.x);
    let dy = f32::from(position.y - drag.mouse.y);
    if !drag.moved && dx.abs() + dy.abs() < DRAG_START {
        return;
    }
    drag.moved = true;
    let canvas = canvas_size(window);
    let mut guides = (Vec::new(), Vec::new());
    let mut placement = drag.base;
    placement.visible = true;
    placement.tie = None;
    let mut live = None;
    match drag.kind {
        Kind::Move => {
            let mut rect = drag.rect;
            rect.x += dx;
            rect.y += dy;
            if !free {
                let (xs, ys) = targets(drag.scope, drag.spec.id, canvas, cx);
                let (x, gx) = state::freeform::snap_axis(rect.x, rect.w, &xs, SNAP);
                let (y, gy) = state::freeform::snap_axis(rect.y, rect.h, &ys, SNAP);
                rect.x = x;
                rect.y = y;
                guides.0.extend(gx);
                guides.1.extend(gy);
            }
            let rect = rect.kept_in(canvas);
            placement.spot = Some(FreeSpot::from_rect(rect, canvas));
            live = Some(rect);
        }
        Kind::Resize(sides) => {
            let min = state::freeform::SIZE_MIN;
            let mut rect = drag.rect.resized(sides, dx, dy, min, canvas);
            if !free {
                // The dragged edges snap to the guides like a moving widget's do, then the
                // rectangle is cut again so the minimum and the window still hold.
                let (xs, ys) = targets(drag.scope, drag.spec.id, canvas, cx);
                let (mut sdx, mut sdy) = (dx, dy);
                if sides.left {
                    let (x, hit) = state::freeform::snap_axis(rect.x, 0., &xs, SNAP);
                    sdx = x - drag.rect.x;
                    guides.0.extend(hit);
                } else if sides.right {
                    let (x, hit) = state::freeform::snap_axis(rect.right(), 0., &xs, SNAP);
                    sdx = x - drag.rect.right();
                    guides.0.extend(hit);
                }
                if sides.top {
                    let (y, hit) = state::freeform::snap_axis(rect.y, 0., &ys, SNAP);
                    sdy = y - drag.rect.y;
                    guides.1.extend(hit);
                } else if sides.bottom {
                    let (y, hit) = state::freeform::snap_axis(rect.bottom(), 0., &ys, SNAP);
                    sdy = y - drag.rect.bottom();
                    guides.1.extend(hit);
                }
                rect = drag.rect.resized(sides, sdx, sdy, min, canvas);
            }
            let both = drag.spec.resize == Resize::Both;
            placement.w = Some(rect.w);
            if both && sides.tall() {
                placement.h = Some(rect.h);
            }
            placement.spot = Some(FreeSpot::from_rect(rect, canvas));
            live = Some(rect);
        }
    }
    let edit = cx.global_mut::<FreeEdit>();
    edit.drag = Some(drag);
    edit.preview = Some((drag.scope, drag.spec.id, placement));
    edit.live = live.map(|rect| (drag.scope, drag.spec.id, rect));
    edit.guides = guides;
}

/// The guides a widget snaps to: the window's edges, its margins and centre lines, and the
/// edges and centres of every other widget of the scope that shows.
fn targets(scope: &'static str, id: &'static str, canvas: (f32, f32), cx: &App) -> (Vec<f32>, Vec<f32>) {
    let (w, h) = canvas;
    let mut xs = vec![0., MARGIN, w / 2., w - MARGIN, w];
    let mut ys = vec![0., MARGIN, h / 2., h - MARGIN, h];
    if let Some(measured) = cx.try_global::<Measured>() {
        for ((held_scope, other), bounds) in measured.0.borrow().iter() {
            let spec = edit(cx)
                .and_then(|edit| edit.scopes.get(scope))
                .and_then(|specs| specs.iter().find(|spec| spec.id == *other));
            let wanted = match spec {
                Some(spec) => outlined(scope, spec, cx),
                None => shown(scope, other, cx),
            };
            if *held_scope != scope || *other == id || !wanted {
                continue;
            }
            let rect = rect(*bounds);
            xs.extend([rect.x, rect.x + rect.w / 2., rect.right()]);
            ys.extend([rect.y, rect.y + rect.h / 2., rect.bottom()]);
        }
    }
    (xs, ys)
}

fn finish(cx: &mut App) {
    let Some(drag) = edit(cx).and_then(|edit| edit.drag) else {
        return;
    };
    let preview = edit(cx).and_then(|edit| edit.preview);
    let live = edit(cx).and_then(|edit| edit.live);
    {
        let edit = cx.global_mut::<FreeEdit>();
        edit.drag = None;
        edit.guides = Default::default();
    }
    let id = drag.spec.id;
    match (drag.moved, preview) {
        (true, Some((_, _, placement))) => {
            let newly = !drag.base.floats() || !drag.base.visible;
            let placement = match live {
                Some((_, _, rect)) => attached(drag.scope, id, placement, rect, cx),
                None => placement,
            };
            commit(drag.scope, cx, |layout| {
                layout.set(id, placement);
                if newly {
                    layout.bring_front(id);
                }
            });
        }
        // A click on a shelf item shows it where it stood.
        _ if drag.shelf => commit(drag.scope, cx, |layout| layout.set_visible(id, true)),
        _ => {}
    }
    let edit = cx.global_mut::<FreeEdit>();
    edit.preview = None;
    edit.live = None;
}

/// Moves the selected widget by `dx`, `dy` pixels, taking it out of its native place first.
fn nudge(dx: f32, dy: f32, window: &Window, cx: &mut App) -> bool {
    let Some((scope, spec)) = selected(cx) else {
        return false;
    };
    if placement(scope, spec.id, cx).locked {
        return true;
    }
    let Some(bounds) = measured(scope, spec.id, cx) else {
        return false;
    };
    let canvas = canvas_size(window);
    let mut rect = rect(bounds);
    rect.x += dx;
    rect.y += dy;
    let rect = rect.kept_in(canvas);
    let held = placement(scope, spec.id, cx);
    let newly = !held.floats();
    let held = attached(scope, spec.id, held, rect, cx);
    commit(scope, cx, |layout| {
        layout.update(spec.id, |placement| {
            if newly && spec.resize != Resize::None && placement.w.is_none() {
                placement.w = Some(rect.w);
            }
            placement.visible = true;
            placement.spot = Some(FreeSpot::from_rect(rect, canvas));
            placement.hold = held.hold;
            placement.tie = held.tie;
        });
        if newly {
            layout.bring_front(spec.id);
        }
    });
    true
}

/// The editor overlay of `scope` while edit mode is on, drawn by the view `host`, which is
/// notified whenever a widget under it moves.
pub(crate) fn chrome(
    scope: &'static str,
    specs: &'static [Spec],
    host: EntityId,
    window: &Window,
    cx: &mut App,
) -> Option<AnyElement> {
    if !EditMode::is_on(cx) || cx.try_global::<FreeEdit>().is_none() {
        return None;
    }
    {
        let held = edit(cx)?;
        if held.hosts.get(scope) != Some(&host) || !held.scopes.contains_key(scope) {
            let edit = cx.global_mut::<FreeEdit>();
            edit.hosts.insert(scope, host);
            edit.scopes.insert(scope, specs);
        }
    }
    let theme = *cx.theme();
    let edit = edit(cx)?;
    let selection = edit.selected.filter(|(held, _)| *held == scope).map(|(_, spec)| spec.id);
    let dragging = edit.drag.filter(|drag| drag.scope == scope);
    let live = edit.live.filter(|(held, _, _)| *held == scope);
    let (vertical, horizontal) = edit.guides.clone();
    let viewport = window.viewport_size();
    let mut layer = div().size_full().relative();

    for spec in specs {
        let placement = placement(scope, spec.id, cx);
        if !outlined(scope, spec, cx) {
            continue;
        }
        let Some(mut bounds) = measured(scope, spec.id, cx) else {
            continue;
        };
        if let Some((_, _, rect)) = live.filter(|(_, id, _)| *id == spec.id) {
            bounds = Bounds::new(
                gpui::point(px(rect.x), px(rect.y)),
                gpui::size(px(rect.w), px(rect.h)),
            );
        }
        let picked = selection == Some(spec.id);
        let held = dragging.is_some_and(|drag| drag.spec.id == spec.id);
        let ink = match picked || held {
            true => theme.primary,
            false => theme.primary.opacity(0.45),
        };
        layer = layer.child(
            div()
                .absolute()
                .left(bounds.origin.x - px(2.))
                .top(bounds.origin.y - px(2.))
                .w(bounds.size.width + px(4.))
                .h(bounds.size.height + px(4.))
                .rounded(px(5.))
                .border_1()
                .when(picked, |this| this.border_2())
                .border_color(ink)
                .when(held, |this| this.bg(theme.primary.opacity(0.06))),
        );
        // Chips of widgets that hold others stand a row higher, so neither covers the other.
        let rise = match spec.container {
            true => (CHIP + 3.) * 2.,
            false => CHIP + 3.,
        };
        let top = f32::from(bounds.origin.y) - rise;
        let top = match top < 0. {
            true => f32::from(bounds.origin.y + bounds.size.height) + 3. + rise - CHIP - 3.,
            false => top,
        };
        let left = match spec.container {
            true => f32::from(bounds.origin.x + bounds.size.width) - 160.,
            false => f32::from(bounds.origin.x),
        }
        .max(0.);
        let room = match spec.container {
            true => px(160.),
            false => bounds.size.width.max(px(CHIP * 2.)),
        };
        let left = left.min(f32::from(viewport.width - room)).max(0.);
        let name = i18n::lookup(spec.label, None);
        let chip_spec = *spec;
        layer = layer.child(
            div()
                .id(SharedString::from(format!("free-chip-{scope}-{}", spec.id)))
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(room)
                .flex()
                .when(spec.container, |this| this.justify_end())
                .child(
                    div()
                        .id(SharedString::from(format!("free-grip-{scope}-{}", spec.id)))
                        .flex()
                        .items_center()
                        .gap(px(3.))
                        .h(px(CHIP))
                        .max_w(room)
                        .px(px(5.))
                        .rounded(px(4.))
                        .text_size(px(11.))
                        .map(|this| match picked {
                            true => this.bg(theme.primary).text_color(theme.primary_foreground),
                            false => this
                                .bg(theme.popover)
                                .text_color(theme.popover_foreground)
                                .border_1()
                                .border_color(ink),
                        })
                        .shadow_sm()
                        .occlude()
                        .when(!placement.locked, |this| this.cursor_grab())
                        .child(
                            svg()
                                .path("icons/grip-vertical.svg")
                                .flex_none()
                                .size(px(10.))
                                .text_color(match picked {
                                    true => theme.primary_foreground,
                                    false => theme.muted_foreground,
                                }),
                        )
                        .when(placement.locked, |this| {
                            this.child(svg().path("icons/lock.svg").flex_none().size(px(10.)).text_color(
                                match picked {
                                    true => theme.primary_foreground,
                                    false => theme.muted_foreground,
                                },
                            ))
                        })
                        .child(div().min_w_0().truncate().child(name))
                        // The cross hides the widget; the shelf brings it back.
                        .child(
                            div()
                                .id(SharedString::from(format!("free-hide-{scope}-{}", spec.id)))
                                .flex_none()
                                .ml(px(2.))
                                .rounded(px(3.))
                                .hover(|style| style.bg(theme.danger.opacity(0.25)))
                                .cursor_pointer()
                                .child(svg().path("icons/x.svg").size(px(10.)).text_color(
                                    match picked {
                                        true => theme.primary_foreground,
                                        false => theme.muted_foreground,
                                    },
                                ))
                                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                    cx.stop_propagation();
                                    let id = chip_spec.id;
                                    commit(scope, cx, |layout| layout.set_visible(id, false));
                                    if selected(cx).is_some_and(|(_, spec)| spec.id == id) {
                                        select(None, cx);
                                    }
                                }),
                        )
                        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                            cx.stop_propagation();
                            begin(scope, chip_spec, Kind::Move, event.position, false, cx);
                        }),
                ),
        );
        if picked && placement.floats() && !placement.locked && spec.resize != Resize::None {
            for (index, (sides, fx, fy, cursor)) in handles(spec.resize).iter().enumerate() {
                let x = bounds.origin.x + bounds.size.width * *fx;
                let y = bounds.origin.y + bounds.size.height * *fy;
                let sides = *sides;
                layer = layer.child(
                    div()
                        .id(SharedString::from(format!("free-size-{scope}-{}-{index}", spec.id)))
                        .absolute()
                        .left(x - px(HANDLE / 2.))
                        .top(y - px(HANDLE / 2.))
                        .size(px(HANDLE))
                        .rounded(px(2.))
                        .bg(theme.primary)
                        .border_1()
                        .border_color(theme.primary_foreground)
                        .occlude()
                        .cursor(*cursor)
                        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                            cx.stop_propagation();
                            begin(scope, chip_spec, Kind::Resize(sides), event.position, false, cx);
                        }),
                );
            }
        }
    }

    for x in vertical {
        layer = layer.child(
            div()
                .absolute()
                .left(px(x))
                .top_0()
                .w(px(1.))
                .h(viewport.height)
                .bg(theme.primary),
        );
    }
    for y in horizontal {
        layer = layer.child(
            div()
                .absolute()
                .top(px(y))
                .left_0()
                .h(px(1.))
                .w(viewport.width)
                .bg(theme.primary),
        );
    }
    // A press on empty ground, away from the edit bar and the selected widget, lets go of the
    // selection. Presses on a chip or a handle select again right after.
    if selection.is_some() && dragging.is_none() {
        let held = selection;
        layer = layer.child(
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                        if phase != DispatchPhase::Bubble || event.button != MouseButton::Left {
                            return;
                        }
                        let inside = |bounds: Option<Bounds<Pixels>>| {
                            bounds.is_some_and(|bounds| bounds.contains(&event.position))
                        };
                        if inside(measured("edit", "bar", cx))
                            || held.is_some_and(|id| inside(measured(scope, id, cx)))
                        {
                            return;
                        }
                        select(None, cx);
                    });
                },
            )
            .absolute()
            .size_full(),
        );
    }
    // While a drag goes on, the whole window hears the pointer, so it can pass over the bars,
    // the edit bar or anything else and still be followed and let go.
    if dragging.is_some() {
        layer = layer.child(
            canvas(
                |_, _, _| {},
                |_, _, window, _| {
                    window.on_mouse_event(|event: &MouseMoveEvent, phase, window, cx| {
                        if phase != DispatchPhase::Bubble {
                            return;
                        }
                        // A button let go outside the window never sends its release.
                        match event.pressed_button {
                            Some(MouseButton::Left) => {
                                drag_to(event.position, event.modifiers.alt, window, cx)
                            }
                            _ => finish(cx),
                        }
                    });
                    window.on_mouse_event(|event: &MouseUpEvent, phase, _, cx| {
                        if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                            finish(cx);
                        }
                    });
                },
            )
            .absolute()
            .size_full(),
        );
    }
    Some(pinned(layer.into_any_element(), CHROME_LAYER, window))
}

/// The resize handles of a widget: the sides they drag, where they stand on its edge as
/// fractions of its width and height, and their cursor.
fn handles(resize: Resize) -> Vec<(Sides, f32, f32, CursorStyle)> {
    let across = CursorStyle::ResizeLeftRight;
    let mut all = vec![
        (Sides::WEST, 0., 0.5, across),
        (Sides::EAST, 1., 0.5, across),
    ];
    if resize == Resize::Both {
        let down = CursorStyle::ResizeUpDown;
        let slash = CursorStyle::ResizeUpRightDownLeft;
        let back = CursorStyle::ResizeUpLeftDownRight;
        all.extend([
            (Sides::NORTH, 0.5, 0., down),
            (Sides::SOUTH, 0.5, 1., down),
            (Sides::NORTH.and(Sides::WEST), 0., 0., back),
            (Sides::NORTH.and(Sides::EAST), 1., 0., slash),
            (Sides::SOUTH.and(Sides::WEST), 0., 1., slash),
            (Sides::SOUTH.and(Sides::EAST), 1., 1., back),
        ]);
    }
    all
}

/// Lays out and prepaints `child` as its own root at the window's origin, so what it places
/// inside lands where it says in the window whatever its parent's alignment.
struct Pinned {
    child: AnyElement,
}

impl Element for Pinned {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.child
            .prepaint_as_root(Point::default(), AvailableSpace::min_size(), window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
