//! The freeform layout of the fullscreen player. Custom.
//!
//! Every part of the player (cover, title and artist, timeline, controls, the lyrics and queue
//! panel, its tabs, the visualizer, and the extra widgets: a lyrics panel, a queue panel, a clock
//! and the next song) is a widget of the `fullscreen` scope of the shared freeform editor
//! (`crate::shared::freeform`). While the layout is stock the player draws its own responsive
//! layout, and edit mode only outlines its parts. The moment one of them is picked, every widget is
//! seeded with where it stands on screen, so the canvas takes over looking exactly like the stock
//! layout, and from then on each widget can be dragged anywhere, resized, hidden, added back,
//! layered, faded and given a card. Undo, redo, snapping guides, arrow nudges and Delete come
//! from the shared editor.
//!
//! The widgets are drawn inside the player rather than deferred over the window like the main
//! window's, so they fade with the player as it opens and closes and stay under its menus.

use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    AnyElement, App, Bounds, Context, MouseButton, Pixels, SharedString, StyleRefinement, Window,
    canvas, div, px,
};
use i18n::t;
use state::fullscreen_layout::{self, FullscreenLayout};
use state::{
    EditMode, FS_SCOPE, FreePlacement, FreeRect, FreeSpot, FsElement, FsSizing, PlaybackState,
    SideTab, Kasana,
};
use ui::{ActiveTheme as _, Artwork, Button, Text, Zoom};

use super::{FullscreenView, dozing};
use crate::chrome::PlayerBar;
use crate::shared::freeform::{self, FreeEdit, Resize, Spec};
use crate::shared::visualizer::SpectrumLook;

/// The scope of the fullscreen player in the freeform model.
pub(super) const SCOPE: &str = FS_SCOPE;

/// The widgets the editor offers, in the order of [`FsElement::ALL`].
pub(super) const WIDGETS: &[Spec] = &[
    Spec::new("cover", "fs-edit-cover")
        .resize(Resize::Width, 360.)
        .surface(),
    Spec::new("meta", "fs-edit-meta").resize(Resize::Width, 480.),
    Spec::new("timeline", "fs-edit-timeline").resize(Resize::Width, 420.),
    Spec::new("controls", "fs-edit-controls").resize(Resize::Width, 420.),
    Spec::new("panel", "fs-edit-panel")
        .resize(Resize::Both, 520.)
        .surface(),
    Spec::new("extras", "fs-edit-extras").surface(),
    Spec::new("visualizer", "fs-edit-visualizer")
        .resize(Resize::Both, 800.)
        .surface(),
    Spec::new("lyrics", "fs-edit-lyrics")
        .resize(Resize::Both, 420.)
        .surface(),
    Spec::new("queue", "fs-edit-queue")
        .resize(Resize::Both, 420.)
        .surface(),
    Spec::new("clock", "fs-edit-clock").resize(Resize::Width, 160.),
    Spec::new("up-next", "fs-edit-up-next").resize(Resize::Width, 300.),
];

/// The scale steps of the text widgets' A- and A+ buttons.
const SCALE_STEP: f32 = 0.1;
/// The opacities the opacity button steps through.
const OPACITIES: [f32; 4] = [1., 0.8, 0.6, 0.4];
/// How often the clock looks at the time.
const CLOCK_TICK: Duration = Duration::from_secs(5);
/// How tall the clock's figures stand against its width.
const CLOCK_TEXT: f32 = 0.34;

/// The spec of `element`.
pub(super) fn spec(element: FsElement) -> Spec {
    WIDGETS
        .iter()
        .copied()
        .find(|spec| spec.id == element.id())
        .unwrap_or(WIDGETS[0])
}

fn rect(bounds: Bounds<Pixels>) -> FreeRect {
    FreeRect::new(
        f32::from(bounds.origin.x),
        f32::from(bounds.origin.y),
        f32::from(bounds.size.width),
        f32::from(bounds.size.height),
    )
}

/// Which widgets paint first when their z order ties: panels, then the visualizer over them, then
/// everything else, which is how the stock layout stacks them.
fn rank(element: FsElement) -> u8 {
    match element {
        FsElement::Panel | FsElement::Lyrics | FsElement::Queue => 0,
        FsElement::Visualizer => 1,
        _ => 2,
    }
}

impl FullscreenView {
    /// The size of the window, which the freeform spots are fractions of.
    pub(super) fn canvas_size(&self) -> (f32, f32) {
        let size = self.viewport.get();
        (f32::from(size.width), f32::from(size.height))
    }

    /// `child`, the widget `element` drawn in its stock place, recording where it stands while
    /// edit mode is on, so the editor can outline it and seed the canvas from it. `wide` gives the
    /// wrapper the whole width, for a widget that stretches. Outside edit mode it is untouched.
    pub(super) fn marked(
        &self,
        element: FsElement,
        wide: bool,
        child: impl IntoElement,
        cx: &App,
    ) -> AnyElement {
        if !EditMode::is_on(cx) {
            return child.into_any_element();
        }
        div()
            .relative()
            .flex()
            .items_center()
            .map(|this| match wide {
                true => this.w_full().min_w_0(),
                false => this.flex_none(),
            })
            .child(child)
            .child(self.measure(element))
            .child(grab(element))
            .into_any_element()
    }

    /// The measuring and grab surfaces of `element` over its parent, for a widget drawn in its
    /// stock place whose wrapper is its own: the panel.
    pub(super) fn handle(&self, element: FsElement) -> impl IntoElement {
        div()
            .absolute()
            .inset_0()
            .child(self.measure(element))
            .child(grab(element))
    }

    /// An empty element over its parent that records the parent's bounds for `element`, for the
    /// shared editor and for this player's own seeding and sizing.
    pub(super) fn measure(&self, element: FsElement) -> impl IntoElement {
        let bounds = self.free_bounds.clone();
        let me = self.me;
        div()
            .absolute()
            .size_full()
            .child(freeform::recorder(SCOPE, element.id()))
            .child(
                canvas(
                    move |at, window, _| {
                        let before = bounds.borrow_mut().insert(element, at);
                        if before != Some(at) {
                            window.on_next_frame(move |_, cx| cx.notify(me));
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
    }

    /// Seeds every widget with where the stock layout drew it, the first time something of the
    /// player is picked in the editor while the layout is stock. Undo goes back to the stock
    /// layout.
    pub(super) fn seed_layout(&mut self, cx: &mut Context<Self>) {
        // Only a new pick seeds, so undoing back to the stock layout with a widget still picked
        // stays there.
        let picked = freeform::selected(cx)
            .filter(|(scope, _)| *scope == SCOPE)
            .map(|(_, spec)| spec.id);
        let fresh = picked.is_some() && picked != self.seen_pick;
        self.seen_pick = picked;
        if !fresh || !EditMode::is_on(cx) || !self.on_show {
            return;
        }
        if !self.settings.read(cx).fullscreen_layout().is_stock() {
            return;
        }
        let canvas = self.canvas_size();
        let measured = self.free_bounds.borrow().clone();
        freeform::commit(SCOPE, cx, move |layout| {
            fullscreen_layout::seed(layout, canvas, |element| {
                measured.get(&element).map(|bounds| rect(*bounds))
            });
        });
    }

    /// Gives a widget that floats without a size the size it last drew at. A drag that started
    /// before the canvas was seeded commits a placement without one, which would otherwise fall
    /// back to a stock size on the next launch. Never touches a widget being dragged.
    pub(super) fn settle_sizes(&mut self, cx: &mut Context<Self>) {
        if !EditMode::is_on(cx) {
            return;
        }
        let layout = self.settings.read(cx).fullscreen_layout();
        if layout.is_stock() {
            return;
        }
        let measured = self.free_bounds.borrow().clone();
        let mut fixes: Vec<(FsElement, Option<f32>, Option<f32>)> = Vec::new();
        for element in FsElement::ALL {
            let stored = layout.placement(element);
            if stored.spot.is_none() || freeform::placement(SCOPE, element.id(), cx) != stored {
                continue;
            }
            let Some(bounds) = measured.get(&element) else {
                continue;
            };
            let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
            let wants_w = matches!(
                element.sizing(),
                FsSizing::Square | FsSizing::Width | FsSizing::Both
            ) && stored.w.is_none();
            let wants_h = element.sizing() == FsSizing::Both && stored.h.is_none();
            if (wants_w || wants_h) && w > 0. && h > 0. {
                fixes.push((element, wants_w.then_some(w), wants_h.then_some(h)));
            }
        }
        if fixes.is_empty() {
            return;
        }
        self.settings.update(cx, |settings, cx| {
            settings.edit_fullscreen_layout(
                |layout| {
                    for (element, w, h) in fixes {
                        layout.update(element.id(), |placement| {
                            placement.w = placement.w.or(w);
                            placement.h = placement.h.or(h);
                        });
                    }
                },
                cx,
            )
        });
    }

    /// Whether `element` shows on the canvas, following a drag that brings it in.
    fn free_shown(&self, element: FsElement, layout: &FullscreenLayout, cx: &App) -> bool {
        let live = freeform::placement(SCOPE, element.id(), cx);
        match element.optional() {
            true => live.visible && (layout.visible(element) || live != layout.placement(element)),
            false => live.visible,
        }
    }

    /// Every widget of a customised layout, each where it floats, in paint order.
    pub(super) fn free_widgets(
        &mut self,
        hide: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let layout = self.settings.read(cx).fullscreen_layout();
        let canvas = self.canvas_size();
        let measured = self.free_bounds.borrow().clone();
        let mut order: Vec<(FsElement, FreePlacement)> = FsElement::ALL
            .into_iter()
            .filter(|element| self.free_shown(*element, &layout, cx))
            .map(|element| (element, freeform::placement(SCOPE, element.id(), cx)))
            .collect();
        order.sort_by_key(|(element, placement)| (placement.z, rank(*element)));
        let mut out = Vec::with_capacity(order.len());
        for (element, placement) in order {
            let last = measured.get(&element).map(|bounds| rect(*bounds));
            let natural = last.map_or((0., 0.), |last| (last.w, last.h));
            let fallback = element.fallback(canvas, natural);
            let width = placement.w.or(last.map(|last| last.w)).unwrap_or(fallback.w);
            let height = placement.h.or(last.map(|last| last.h)).unwrap_or(fallback.h);
            let Some(content) = self.free_content(element, &layout, width, height, hide, window, cx)
            else {
                continue;
            };
            let spot = placement
                .spot
                .unwrap_or_else(|| FreeSpot::from_rect(fallback, canvas));
            out.push(self.float(element, placement, spot, width, height, last, content, cx));
        }
        out
    }

    /// `content` floating at `spot`, the way `shared::freeform::float` places a widget, but inside
    /// the player: a window-sized strip lines the widget up with its anchor and its offset moves
    /// it from there. It is kept inside the window as it last measured.
    #[allow(clippy::too_many_arguments)]
    fn float(
        &self,
        element: FsElement,
        placement: FreePlacement,
        spot: FreeSpot,
        width: f32,
        height: f32,
        last: Option<FreeRect>,
        content: AnyElement,
        cx: &App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let spec = spec(element);
        let canvas = self.canvas_size();
        let viewport = self.viewport.get();
        let origin = self.root_origin.get();
        let (fx, fy) = spot.anchor.factors();
        let (mut dx, mut dy) = spot.offset(canvas);
        if let Some(last) = last {
            let size = (last.w, last.h);
            let (x, y) = spot.origin(size, canvas);
            let kept = FreeRect::new(x, y, size.0, size.1).kept_in(canvas);
            dx += kept.x - x;
            dy += kept.y - y;
        }
        let sized_w = matches!(
            element.sizing(),
            FsSizing::Square | FsSizing::Width | FsSizing::Both
        );
        let sized_h = element.sizing() == FsSizing::Both;
        let card = placement.card && !spec.surface;
        let pad = theme.metrics.pad / 2.;
        // The visualizer lets the pointer through to what lies under it.
        let solid = element != FsElement::Visualizer;
        let body = div()
            .id(SharedString::from(format!("fs-free-{}", element.id())))
            .relative()
            .left(px(dx))
            .top(px(dy))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .when(sized_w, |this| this.w(px(width)))
            .when(sized_h, |this| this.h(px(height)))
            .when(card, |this| {
                this.p(pad)
                    .rounded(theme.radius + pad)
                    .bg(theme.sidebar.opacity(0.85))
                    .border_1()
                    .border_color(theme.border)
                    .shadow_md()
            })
            .when(placement.alpha() < 1., |this| this.opacity(placement.alpha()))
            .when(solid, |this| this.occlude())
            .when(solid, |this| this.on_click(|_, _, cx| cx.stop_propagation()))
            .child(content)
            .child(self.measure(element))
            .when(EditMode::is_on(cx), |this| this.child(grab(element)));
        div()
            .absolute()
            .left(-origin.x)
            .top(-origin.y)
            .w(viewport.width)
            .h(viewport.height)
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
            .child(body)
            .into_any_element()
    }

    /// What `element` draws on the canvas, `width` by `height` where it takes a size. `None`
    /// draws nothing, such as the panel while the tabs show the cover outside edit mode.
    #[allow(clippy::too_many_arguments)]
    fn free_content(
        &mut self,
        element: FsElement,
        layout: &FullscreenLayout,
        width: f32,
        height: f32,
        hide: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let theme = *cx.theme();
        let editing = EditMode::is_on(cx);
        let (w, h) = (px(width), px(height));
        Some(match element {
            FsElement::Cover => {
                let side = ui::snapped(w, window);
                self.artwork(side, side, side, false, cx).into_any_element()
            }
            FsElement::Meta => div()
                .w(w)
                .child(self.meta(
                    hide,
                    Pixels::ZERO,
                    layout.align(element),
                    layout.scale(element),
                    cx,
                ))
                .into_any_element(),
            FsElement::Timeline => {
                dozing(div().w(w).child(self.seek(cx)), hide).into_any_element()
            }
            FsElement::Controls => {
                dozing(div().w(w).child(self.deck_row(window, cx)), hide).into_any_element()
            }
            FsElement::Extras => {
                if !layout.visible(FsElement::Panel) && !editing {
                    return None;
                }
                dozing(div().child(self.pill(cx)), hide).into_any_element()
            }
            FsElement::Panel => match self.shown_panel() {
                Some(_) => {
                    let lyrics = self.shown_panel() == Some(SideTab::Lyrics);
                    let perch = self.aside.update(cx, |aside, cx| aside.perch(window, cx));
                    div()
                        .relative()
                        .w(w)
                        .h(h)
                        .min_h_0()
                        .child(
                            self.aside
                                .clone()
                                .cached(StyleRefinement::default().size_full())
                                .when(lyrics, |this| this.island()),
                        )
                        .children(perch)
                        .into_any_element()
                }
                None if editing => placeholder(w, h, t!("fs-edit-panel-closed"), cx),
                None => return None,
            },
            FsElement::Lyrics | FsElement::Queue => {
                let aside = match element {
                    FsElement::Lyrics => self.lyrics_aside.clone(),
                    _ => self.queue_aside.clone(),
                };
                let perch = aside.update(cx, |aside, cx| aside.perch(window, cx));
                div()
                    .relative()
                    .w(w)
                    .h(h)
                    .min_h_0()
                    .child(aside.cached(StyleRefinement::default().size_full()))
                    .children(perch)
                    .into_any_element()
            }
            FsElement::Visualizer => {
                let presence = self.visualizer.presence();
                if presence <= 0. {
                    return editing.then(|| placeholder(w, h, t!("fs-edit-visualizer-idle"), cx));
                }
                let settings = self.settings.read(cx);
                let style = self.playback.read(cx).visualizer_style(cx);
                let tuning = settings.visualizer_tuning(style);
                let tint = match crate::shared::ambient::shown(cx) {
                    true => theme.tint.map(|tint| theme.primary_of(tint)),
                    false => None,
                };
                let look = SpectrumLook {
                    max: h,
                    style,
                    tuning,
                    tint,
                    corner: None,
                };
                let changed = self
                    .spectrum
                    .update(cx, |spectrum, _| spectrum.set_look(look));
                div()
                    .relative()
                    .w(w)
                    .h(h)
                    .child(match changed {
                        true => div().size_full().child(self.spectrum.clone()).into_any_element(),
                        false => self
                            .spectrum
                            .clone()
                            .cached(StyleRefinement::default().size_full())
                            .island()
                            .into_any_element(),
                    })
                    .into_any_element()
            }
            FsElement::Clock => {
                let now = jiff::Timestamp::now().to_zoned_datetime(jiff::tz::TimeZone::system());
                let text = SharedString::from(now.strftime("%H:%M").to_string());
                div()
                    .w(w)
                    .flex()
                    .justify_center()
                    .text_size((w * CLOCK_TEXT).max(px(12.)))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .font_features(ui::tabular())
                    .text_color(theme.foreground)
                    .child(text)
                    .into_any_element()
            }
            FsElement::UpNext => {
                dozing(div().w(w).child(self.up_next(layout.scale(element), cx)), hide)
                    .into_any_element()
            }
        })
    }

    /// The next song: its cover, title and artists under a small heading.
    fn up_next(&self, scale: f32, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let next = self.queue.read(cx).upcoming().next().cloned();
        let side = theme.text(Text::Body) * 2.6 * scale;
        div()
            .flex()
            .flex_col()
            .gap_1()
            .w_full()
            .min_w_0()
            .child(
                div()
                    .text_size(theme.text(Text::Tiny) * scale)
                    .text_color(theme.muted_foreground)
                    .child(t!("fs-up-next")),
            )
            .child(match next {
                Some(track) => div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .child(Artwork::new(track.cover.clone()).size(side))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(theme.text(Text::Body) * scale)
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(SharedString::from(track.name.clone())),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(theme.text(Text::Small) * scale)
                                    .text_color(theme.muted_foreground)
                                    .child(SharedString::from(track.artists.clone())),
                            ),
                    )
                    .into_any_element(),
                None => div()
                    .text_size(theme.text(Text::Small) * scale)
                    .text_color(theme.muted_foreground)
                    .child(t!("fs-up-next-none"))
                    .into_any_element(),
            })
    }

    /// Keeps the clock on time while it shows, and lets it rest otherwise.
    pub(super) fn tick_clock(&mut self, shows: bool, cx: &mut Context<Self>) {
        match shows && self.on_show {
            false => self.clock_tick = None,
            true if self.clock_tick.is_some() => {}
            true => {
                self.clock_tick = Some(cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor().timer(CLOCK_TICK).await;
                        if this.update(cx, |this, cx| this.redraw(cx)).is_err() {
                            break;
                        }
                    }
                }));
            }
        }
    }

    /// Whether the spectrum is wanted on a customised canvas: the visualizer widget shows, a
    /// style is chosen and this device plays.
    pub(super) fn free_spectrum(&self, layout: &FullscreenLayout, cx: &App) -> bool {
        layout.visible(FsElement::Visualizer)
            && self.playback.read(cx).visualizer_style(cx).shown()
            && self.playback.read(cx).steered(cx).is_none()
    }

    /// Whether the playback is moving, for the spectrum.
    pub(super) fn playing(&self, cx: &App) -> bool {
        matches!(
            self.playback.read(cx).state(),
            PlaybackState::Playing | PlaybackState::Loading
        )
    }

    /// The edit bar of the player: its title, undo and redo, the selected widget's tools, the
    /// shelf of hidden widgets, the saved layouts, reset and done. It floats under the title bar
    /// and nothing can hide it, so edit mode always has a way out.
    pub(super) fn tray(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let theme = *cx.theme();
        let layout = self.settings.read(cx).fullscreen_layout();
        let canvas = self.canvas_size();
        let (can_undo, can_redo) = freeform::history(cx);
        let stock = layout.is_stock();
        let low = cx.try_global::<FreeEdit>().is_some_and(|edit| edit.bar_low);
        let armed = freeform::reset_armed(SCOPE, cx);

        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap_1()
            .child(
                div()
                    .px_2()
                    .text_color(theme.foreground)
                    .child(t!("fs-edit-tray")),
            )
            .child(
                Button::new("fs-edit-undo")
                    .ghost()
                    .small()
                    .icon("icons/undo-2.svg")
                    .tooltip_above("fs-edit-undo")
                    .disabled(!can_undo)
                    .on_click(|_, _, cx| {
                        freeform::undo(cx);
                    }),
            )
            .child(
                Button::new("fs-edit-redo")
                    .ghost()
                    .small()
                    .icon("icons/redo-2.svg")
                    .tooltip_above("fs-edit-redo")
                    .disabled(!can_redo)
                    .on_click(|_, _, cx| {
                        freeform::redo(cx);
                    }),
            )
            .child(
                Button::new("fs-edit-bar-move")
                    .ghost()
                    .small()
                    .icon(match low {
                        true => "icons/chevron-up.svg",
                        false => "icons/chevron-down.svg",
                    })
                    .tooltip_above("fs-edit-bar-move")
                    .on_click(|_, _, cx| {
                        if cx.try_global::<FreeEdit>().is_some() {
                            let edit = cx.global_mut::<FreeEdit>();
                            edit.bar_low = !edit.bar_low;
                        }
                    }),
            )
            .child(
                Button::new("fs-edit-reset")
                    .map(|button| match armed {
                        true => button.destructive(),
                        false => button.ghost(),
                    })
                    .small()
                    .label(match armed {
                        true => t!("free-reset-confirm"),
                        false => t!("fs-edit-reset"),
                    })
                    .tooltip_above("free-reset-tip")
                    .disabled(stock)
                    .on_click(|_, _, cx| {
                        freeform::reset_all(SCOPE, cx, |cx| {
                            freeform::commit(SCOPE, cx, |layout| layout.reset());
                        });
                    }),
            )
            .child(
                Button::new("fs-edit-done")
                    .primary()
                    .small()
                    .label(t!("fs-edit-done"))
                    .on_click(|_, _, cx| EditMode::set(false, cx)),
            );

        let hint = div()
            .text_size(theme.text(Text::Small))
            .text_color(theme.muted_foreground)
            .child(match stock {
                true => t!("fs-edit-hint-stock"),
                false => t!("fs-edit-hint"),
            });

        // The shelf: a chip per hidden widget. A click adds it back, a drag drops it where the
        // pointer lets go.
        let shelf = layout.hidden();
        let measured = self.free_bounds.borrow().clone();
        let shelf_row = (!shelf.is_empty()).then(|| {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_1()
                .child(
                    div()
                        .pr_1()
                        .text_size(theme.text(Text::Small))
                        .text_color(theme.muted_foreground)
                        .child(t!("fs-edit-add")),
                )
                .children(shelf.into_iter().map(|element| {
                    let spec = spec(element);
                    div()
                        .id(SharedString::from(format!("fs-edit-shelf-{}", element.id())))
                        .flex()
                        .items_center()
                        .gap_1()
                        .h(theme.metrics.control_small)
                        .px_2()
                        .rounded(theme.radius)
                        .border_1()
                        .border_dashed()
                        .border_color(theme.primary.opacity(0.6))
                        .bg(theme.secondary)
                        .hover(|style| style.bg(theme.secondary_hover))
                        .cursor_grab()
                        .text_size(theme.text(Text::Small))
                        .child("+")
                        .child(i18n::lookup(element.label_key(), None))
                        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                            cx.stop_propagation();
                            freeform::begin_shelf_drag(SCOPE, spec, event.position, cx);
                        })
                        .on_click({
                            let measured = measured.clone();
                            move |_, _, cx| {
                                let measured = measured.clone();
                                freeform::commit(SCOPE, cx, move |layout| {
                                    // A widget added to the stock layout keeps the rest where
                                    // they stand.
                                    if layout.is_stock() {
                                        fullscreen_layout::seed(layout, canvas, |element| {
                                            measured.get(&element).map(|bounds| rect(*bounds))
                                        });
                                    }
                                    fullscreen_layout::add(layout, element, canvas, (160., 48.));
                                });
                            }
                        })
                }))
                .into_any_element()
        });

        let bar = div()
            .id("fs-edit-tray")
            .relative()
            .child(freeform::bar_recorder())
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .p_2()
            .max_w(px(760.))
            .rounded(theme.radius + theme.metrics.pad)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .border_1()
            .border_color(theme.border)
            .shadow_lg()
            .on_click(|_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(header)
            .child(hint)
            .children(self.selection_row(&layout, cx))
            .children(shelf_row)
            .child(presets_row(&layout, cx));
        let foot = ui::snapped(theme.metrics.player_bar, window) + px(8.);
        div()
            .absolute()
            .map(|this| match low {
                true => this.bottom(foot),
                false => this.top(theme.metrics.title_bar + px(8.)),
            })
            .left_0()
            .right_0()
            .flex()
            .justify_center()
            .child(bar)
            .into_any_element()
    }

    /// The tools of the selected widget: front, back, opacity, card, text size where it has one,
    /// and hide.
    fn selection_row(&self, layout: &FullscreenLayout, cx: &App) -> Option<AnyElement> {
        let (scope, spec) = freeform::selected(cx).filter(|(scope, _)| *scope == SCOPE)?;
        let element = FsElement::from_id(spec.id)?;
        let theme = *cx.theme();
        let placement = layout.placement(element);
        let id = spec.id;
        let opacity = OPACITIES
            .iter()
            .position(|step| (placement.alpha() - step).abs() < 0.05)
            .unwrap_or(0);
        let next_opacity = OPACITIES[(opacity + 1) % OPACITIES.len()];
        let scales = matches!(element, FsElement::Meta | FsElement::UpNext);
        let scale = layout.scale(element);
        let button = |key: &'static str| {
            Button::new(SharedString::from(format!("fs-edit-{key}")))
                .ghost()
                .small()
        };
        Some(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_1()
                .px(theme.metrics.pad)
                .py(px(2.))
                .rounded(theme.radius)
                .bg(theme.secondary)
                .child(
                    div()
                        .pr_2()
                        .text_color(theme.foreground)
                        .child(i18n::lookup(spec.label, None)),
                )
                .child(
                    button("front")
                        .icon("icons/chevron-up.svg")
                        .tooltip_above("fs-edit-front")
                        .on_click(move |_, _, cx| {
                            freeform::commit(scope, cx, |layout| layout.bring_front(id))
                        }),
                )
                .child(
                    button("back")
                        .icon("icons/chevron-down.svg")
                        .tooltip_above("fs-edit-back")
                        .on_click(move |_, _, cx| {
                            freeform::commit(scope, cx, |layout| layout.send_back(id))
                        }),
                )
                .child(
                    button("opacity")
                        .label(SharedString::from(format!(
                            "{}%",
                            (OPACITIES[opacity] * 100.).round()
                        )))
                        .tooltip_above("fs-edit-opacity")
                        .on_click(move |_, _, cx| {
                            freeform::commit(scope, cx, |layout| {
                                layout.update(id, |placement| placement.opacity = next_opacity)
                            })
                        }),
                )
                .when(!spec.surface, |this| {
                    this.child(
                        button("card")
                            .icon("icons/layout-grid.svg")
                            .selected(placement.card && placement.floats())
                            .tooltip_above("fs-edit-card")
                            .on_click(move |_, _, cx| {
                                freeform::commit(scope, cx, |layout| {
                                    layout.update(id, |placement| {
                                        placement.card = !(placement.card && placement.spot.is_some())
                                    })
                                })
                            }),
                    )
                })
                .when(scales, |this| {
                    this.child(
                        button("smaller")
                            .label(SharedString::from("A-"))
                            .tooltip_above("fs-edit-smaller")
                            .disabled(scale <= state::SCALE_MIN + 0.01)
                            .on_click(move |_, _, cx| {
                                freeform::commit(scope, cx, |layout| {
                                    layout.update(id, |placement| {
                                        placement.scale = step_scale(placement.scale, -SCALE_STEP)
                                    })
                                })
                            }),
                    )
                    .child(
                        div()
                            .text_color(theme.muted_foreground)
                            .child(format!("{}%", (scale * 100.).round() as i32)),
                    )
                    .child(
                        button("larger")
                            .label(SharedString::from("A+"))
                            .tooltip_above("fs-edit-larger")
                            .disabled(scale >= state::SCALE_MAX - 0.01)
                            .on_click(move |_, _, cx| {
                                freeform::commit(scope, cx, |layout| {
                                    layout.update(id, |placement| {
                                        placement.scale = step_scale(placement.scale, SCALE_STEP)
                                    })
                                })
                            }),
                    )
                })
                .child(
                    button("lock")
                        .icon("icons/lock.svg")
                        .selected(placement.locked)
                        .tooltip_above("free-lock")
                        .on_click(move |_, _, cx| {
                            freeform::commit(scope, cx, |layout| {
                                layout.set_locked(id, !placement.locked)
                            })
                        }),
                )
                .child(
                    button("hide")
                        .icon("icons/x.svg")
                        .label(t!("fs-edit-hide"))
                        .tooltip_above("fs-edit-hide-tip")
                        .on_click(move |_, _, cx| {
                            freeform::commit(scope, cx, |layout| layout.set_visible(id, false));
                            freeform::select(None, cx);
                        }),
                )
                .into_any_element(),
        )
    }

    /// The player once its layout is customised: every widget floating where the listener put
    /// it, the leave button in its corner, and the editor over them in edit mode.
    pub(super) fn render_free(
        &mut self,
        hide: f32,
        idle: f32,
        zoomed: Zoom,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *cx.theme();
        let me = self.me;
        let editing = EditMode::is_on(cx);
        let layout = self.settings.read(cx).fullscreen_layout();
        let spectrum = self
            .free_spectrum(&layout, cx)
            .then(|| self.playback.read(cx).spectrum(cx))
            .flatten();
        match spectrum {
            Some(spectrum) => {
                let playing = self.playing(cx);
                self.visualizer.show(me, spectrum, playing, window)
            }
            None => self.visualizer.hide(me, window),
        }
        self.aside
            .update(cx, |aside, cx| aside.set_bar_clearance(Pixels::ZERO, cx));
        let widgets = self.free_widgets(hide, window, cx);
        let drop = PlayerBar::fullscreen_drop(window, cx);
        let frosted = crate::shared::ambient::shown(cx);
        let corner = (idle < 1.).then(|| {
            div()
                .id("fullscreen-corner")
                .occlude()
                .absolute()
                .bottom(-drop)
                .right_5()
                .h(ui::snapped(theme.metrics.player_bar, window))
                .flex()
                .items_center()
                .child(self.leave(idle, frosted, false, window, cx))
        });
        let zoom = self.cover_zoom.clone();
        self.root(cx)
            .children(widgets)
            .children(corner)
            .when(!self.awake && self.on_show, |this| this.child(self.dormant(cx)))
            .when(editing, |this| this.children(self.edit_layer(window, cx)))
            .children(self.menu(cx))
            .child(
                canvas(
                    move |_, window, _| {
                        if zoom.get() != zoomed {
                            window.on_next_frame(move |_, cx| cx.notify(me));
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute(),
            )
            .into_any_element()
    }

    /// The edit overlay of the shared editor (outlines, drag chips, resize handles and guides)
    /// with this player's edit bar, while edit mode is on.
    pub(super) fn edit_layer(&self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut out = Vec::new();
        if let Some(chrome) = freeform::chrome(SCOPE, WIDGETS, self.me, window, cx) {
            out.push(chrome);
        }
        out.push(self.tray(window, cx));
        out
    }

    /// Records where the visualizer stands in the stock layout, which takes no element of its
    /// own to measure: along the bottom of the player, `height` tall.
    pub(super) fn mark_visualizer(&self, height: Pixels) {
        let origin = self.root_origin.get();
        let size = self.root_bounds.get().size;
        if size.width <= Pixels::ZERO {
            return;
        }
        let at = Bounds::new(
            gpui::point(origin.x, origin.y + size.height - height),
            gpui::size(size.width, height),
        );
        self.free_bounds.borrow_mut().insert(FsElement::Visualizer, at);
    }
}

/// Steps a text scale by `by`, rounded to a tenth and kept in range.
fn step_scale(scale: f32, by: f32) -> f32 {
    ((scale + by).clamp(state::SCALE_MIN, state::SCALE_MAX) * 10.).round() / 10.
}

/// A surface over a widget in edit mode that takes the pointer from it: a press starts moving
/// the widget, which also picks it, so the whole widget is its own handle.
fn grab(element: FsElement) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("fs-edit-grab-{}", element.id())))
        .absolute()
        .inset_0()
        .occlude()
        .cursor_grab()
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            cx.stop_propagation();
            freeform::begin_drag(SCOPE, spec(element), event.position, cx);
        })
        .on_click(|_, _, cx| cx.stop_propagation())
}

/// A dashed box naming what an empty widget would show, so it can still be placed in edit mode.
fn placeholder(w: Pixels, h: Pixels, text: SharedString, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    div()
        .w(w)
        .h(h)
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius * 2.)
        .border_1()
        .border_dashed()
        .border_color(theme.muted_foreground.opacity(0.5))
        .text_color(theme.muted_foreground)
        .text_size(theme.text(Text::Small))
        .child(text)
        .into_any_element()
}

/// The saved layouts of the player: a chip per preset that applies it, with a cross that forgets
/// it, and "Save layout" under a fresh name.
fn presets_row(layout: &FullscreenLayout, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let active = layout.0.preset.clone();
    let chips = layout.0.presets.keys().cloned().map(|name| {
        let on = active.as_deref() == Some(name.as_str());
        let apply = name.clone();
        let forget = name.clone();
        div()
            .flex()
            .items_center()
            .child(
                Button::new(SharedString::from(format!("fs-preset-{name}")))
                    .small()
                    .map(|button| match on {
                        true => button.primary(),
                        false => button.ghost(),
                    })
                    .label(SharedString::from(name.clone()))
                    .on_click(move |_, _, cx| {
                        let apply = apply.clone();
                        let named = apply.clone();
                        freeform::commit(SCOPE, cx, move |layout| {
                            layout.apply_preset(&apply);
                        });
                        freeform::toast("toast-free-applied", Some(named), cx);
                    }),
            )
            .child(
                Button::new(SharedString::from(format!("fs-preset-forget-{name}")))
                    .ghost()
                    .small()
                    .icon("icons/x.svg")
                    .tooltip_above("fs-edit-preset-forget")
                    .on_click(move |_, _, cx| {
                        let forget = forget.clone();
                        freeform::commit(SCOPE, cx, move |layout| layout.delete_preset(&forget));
                    }),
            )
    });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap_1()
        .child(
            div()
                .pr_1()
                .text_color(theme.muted_foreground)
                .text_size(theme.text(Text::Small))
                .child(t!("fs-edit-presets")),
        )
        .children(chips)
        .child(
            Button::new("fs-preset-save")
                .small()
                .ghost()
                .icon("icons/plus.svg")
                .label(t!("fs-edit-preset-save"))
                .disabled(layout.is_stock())
                .on_click(|_, _, cx| {
                    let name = Kasana::global(cx)
                        .settings
                        .read(cx)
                        .free_layout(SCOPE)
                        .fresh_name(&i18n::lookup("fs-edit-preset-default", None));
                    freeform::commit(SCOPE, cx, |layout| layout.save_preset(&name));
                    freeform::toast("toast-free-saved", Some(name), cx);
                }),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_element_has_its_spec_in_order() {
        assert_eq!(WIDGETS.len(), FsElement::ALL.len());
        for (spec, element) in WIDGETS.iter().zip(FsElement::ALL) {
            assert_eq!(spec.id, element.id());
            assert_eq!(spec.label, element.label_key());
        }
    }
}
