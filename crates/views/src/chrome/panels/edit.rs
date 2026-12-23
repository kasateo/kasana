//! The floating edit bar of the layout edit mode. Custom.
//!
//! While [`state::EditMode`] is on, the bars draw their items as tiles (see [`super::arranging`])
//! that drag between slots, and take a cross badge that hides them. On top of that every part of
//! the main window is a freeform widget (`crate::shared::freeform`): it gets an outline and a
//! chip that drags it anywhere, snapping to the window and the other widgets.
//!
//! This bar floats over everything with: undo and redo, the selected widget's tools (front,
//! back, opacity, card, back to its bar, hide), the shelf of hidden widgets and of every item no
//! slot holds (a click adds one back where it belongs, a drag drops it where the listener aims),
//! the saved layouts with "Save layout as", Reset and Done. It is not a widget or an [`Item`] and
//! nothing can hide it, so edit mode always has a way out, as the shortcut and Escape do too.

use gpui::accesskit::Role;
use gpui::prelude::*;
use gpui::{AnyElement, App, Entity, Global, MouseButton, SharedString, Window, deferred, div, px};
use i18n::t;
use router::Destination;
use state::{FreeHold, EditMode, Item, Kasana};
use ui::{ActiveTheme as _, Button, Input};

use super::{Shape, catcher, figure, flying, held, label, landing, landing_spot, lifted, offered};
use crate::shared::freeform::{self, FreeEdit, main};

/// How far below the top of the page the bar floats.
const TOP: f32 = 0.75;
/// How many rows of tiles the shelf shows before it scrolls.
const ROWS: f32 = 2.;
/// The widest the bar grows, in tile widths.
const REACH: f32 = 11.;
/// The opacities the opacity button steps through.
const OPACITIES: [f32; 4] = [1., 0.8, 0.6, 0.4];

/// The name field of "Save layout as", kept for as long as the app runs.
struct PresetField(Entity<Input>);

impl Global for PresetField {}

fn preset_field(cx: &mut App) -> Entity<Input> {
    if let Some(field) = cx.try_global::<PresetField>() {
        return field.0.clone();
    }
    let field = cx.new(|cx| Input::new("free-preset-hint", cx).compact());
    cx.set_global(PresetField(field.clone()));
    field
}

/// The edit bar with the drag overlays, or `None` while edit mode is off or the customize page,
/// which has its own, is open.
pub(crate) fn overlay(window: &Window, cx: &mut App) -> Option<AnyElement> {
    if !EditMode::is_on(cx) || router::trail(cx).read(cx).current() == Destination::Customize {
        return None;
    }
    let field = preset_field(cx);
    let theme = *cx.theme();
    let tile = super::tile_size(cx);
    let offers = Kasana::global(cx).settings.read(cx).panels().unplaced();
    let layout = Kasana::global(cx).settings.read(cx).free_layout(main::SCOPE);
    let hidden: Vec<freeform::Spec> = main::WIDGETS
        .iter()
        .copied()
        .filter(|spec| !layout.get(spec.id).visible)
        .collect();
    let count = offers.len() + hidden.len();
    let mut tiles = hidden
        .iter()
        .enumerate()
        .map(|(index, spec)| widget_tile(*spec, index, count, cx))
        .collect::<Vec<_>>();
    tiles.extend(
        offers
            .into_iter()
            .enumerate()
            .map(|(index, item)| shelf_tile(item, hidden.len() + index, count, cx)),
    );
    let (can_undo, can_redo) = freeform::history(cx);
    let low = cx.try_global::<FreeEdit>().is_some_and(|edit| edit.bar_low);
    let armed = freeform::reset_armed(main::SCOPE, cx);

    let header = div()
        .flex()
        .items_center()
        .gap_1()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .pr_2()
                .text_color(theme.foreground)
                .child(t!("panels-edit-title")),
        )
        .child(
            Button::new("edit-undo")
                .ghost()
                .small()
                .icon("icons/undo-2.svg")
                .tooltip("free-undo")
                .disabled(!can_undo)
                .on_click(|_, _, cx| {
                    freeform::undo(cx);
                }),
        )
        .child(
            Button::new("edit-redo")
                .ghost()
                .small()
                .icon("icons/redo-2.svg")
                .tooltip("free-redo")
                .disabled(!can_redo)
                .on_click(|_, _, cx| {
                    freeform::redo(cx);
                }),
        )
        .child(
            Button::new("edit-bar-move")
                .ghost()
                .small()
                .icon(match low {
                    true => "icons/chevron-up.svg",
                    false => "icons/chevron-down.svg",
                })
                .tooltip("free-bar-move")
                .on_click(|_, _, cx| {
                    if cx.try_global::<FreeEdit>().is_some() {
                        let edit = cx.global_mut::<FreeEdit>();
                        edit.bar_low = !edit.bar_low;
                    }
                }),
        )
        .child(
            Button::new("edit-reset")
                .map(|button| match armed {
                    true => button.destructive(),
                    false => button.ghost(),
                })
                .icon("icons/undo-2.svg")
                .label(match armed {
                    true => t!("free-reset-confirm"),
                    false => t!("panels-restore"),
                })
                .tooltip("free-reset-tip")
                .on_click(|_, _, cx| {
                    freeform::reset_all(main::SCOPE, cx, |cx| {
                        super::restore(cx);
                        freeform::commit(main::SCOPE, cx, |layout| layout.reset());
                    });
                }),
        )
        .child(
            Button::new("edit-done")
                .primary()
                .label(t!("panels-done"))
                .on_click(|_, _, cx| EditMode::set(false, cx)),
        );

    let bar = div()
        .id("edit-bar")
        .relative()
        .child(freeform::bar_recorder())
        .role(Role::Toolbar)
        .aria_label(t!("panels-edit-title"))
        .occlude()
        .flex()
        .flex_col()
        .gap(theme.metrics.pad)
        .p(theme.metrics.pad * 1.5)
        .max_w(tile.width * REACH)
        .rounded(theme.radius + theme.metrics.pad)
        .bg(theme.sidebar)
        .border_1()
        .border_color(theme.border)
        .shadow_lg()
        .child(header)
        .child(
            div()
                .text_color(theme.muted_foreground)
                .text_size(theme.text(ui::Text::Small))
                .child(t!("panels-edit-hint")),
        )
        .children(selection_row(&layout, cx))
        .child(
            div()
                .id("edit-shelf")
                .role(Role::List)
                .aria_label(t!("panels-offers"))
                .flex()
                .flex_wrap()
                .justify_center()
                .gap(theme.metrics.pad)
                .max_h((tile.height + theme.metrics.pad) * ROWS)
                .overflow_y_scroll()
                .children(tiles),
        )
        .child(presets_row(&layout, field, cx));

    Some(
        div()
            .absolute()
            .size_full()
            .child(
                deferred(
                    div()
                        .absolute()
                        .map(|this| match low {
                            true => this.bottom(theme.metrics.inset * TOP + px(0.)),
                            false => this.top(theme.metrics.inset * TOP + px(0.)),
                        })
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .child(bar),
                )
                .with_priority(5),
            )
            .children(flying(window, cx))
            .children(held(window, cx))
            .child(catcher())
            .into_any_element(),
    )
}

/// The tools of the selected widget, or `None` when nothing of the main window is selected.
fn selection_row(layout: &state::FreeLayout, cx: &App) -> Option<AnyElement> {
    let (scope, spec) = freeform::selected(cx).filter(|(scope, _)| *scope == main::SCOPE)?;
    let theme = *cx.theme();
    let placement = layout.get(spec.id);
    let floating = placement.floats();
    let id = spec.id;
    let opacity = OPACITIES
        .iter()
        .position(|step| (placement.alpha() - step).abs() < 0.05)
        .unwrap_or(0);
    let next_opacity = OPACITIES[(opacity + 1) % OPACITIES.len()];
    Some(
        div()
            .flex()
            .flex_wrap()
            .items_center()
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
                Button::new("free-front")
                    .ghost()
                    .small()
                    .icon("icons/chevron-up.svg")
                    .tooltip("free-front")
                    .on_click(move |_, _, cx| {
                        freeform::commit(scope, cx, |layout| layout.bring_front(id))
                    }),
            )
            .child(
                Button::new("free-back")
                    .ghost()
                    .small()
                    .icon("icons/chevron-down.svg")
                    .tooltip("free-back")
                    .on_click(move |_, _, cx| {
                        freeform::commit(scope, cx, |layout| layout.send_back(id))
                    }),
            )
            .child(
                Button::new("free-opacity")
                    .ghost()
                    .small()
                    .label(SharedString::from(format!(
                        "{}%",
                        (OPACITIES[opacity] * 100.).round()
                    )))
                    .tooltip("free-opacity")
                    .on_click(move |_, _, cx| {
                        freeform::commit(scope, cx, |layout| {
                            layout.update(id, |placement| placement.opacity = next_opacity)
                        })
                    }),
            )
            .when(floating && !spec.surface, |this| {
                this.child(
                    Button::new("free-card")
                        .ghost()
                        .small()
                        .icon("icons/layout-grid.svg")
                        .selected(placement.card)
                        .tooltip("free-card")
                        .on_click(move |_, _, cx| {
                            freeform::commit(scope, cx, |layout| {
                                layout.update(id, |placement| placement.card = !placement.card)
                            })
                        }),
                )
            })
            .when(floating, |this| {
                this.child(
                    Button::new("free-dock")
                        .ghost()
                        .small()
                        .icon("icons/pin.svg")
                        .label(t!("free-return"))
                        .tooltip("free-return-tip")
                        .on_click(move |_, _, cx| {
                            freeform::commit(scope, cx, |layout| layout.dock(id))
                        }),
                )
            })
            .when(floating && freeform::attaches(id, state::FreeHost::Player), |this| {
                let hold = placement.hold;
                let mut next = hold.next();
                if next == FreeHold::Dock && !freeform::attaches(id, state::FreeHost::Dock) {
                    next = next.next();
                }
                let label = match (hold, placement.tie.map(|tie| tie.to)) {
                    (FreeHold::Free, _) => t!("free-hold-free"),
                    (FreeHold::Player, _) => t!("free-hold-player"),
                    (FreeHold::Dock, _) => t!("free-hold-dock"),
                    (_, Some(state::FreeHost::Player)) => t!("free-hold-auto-player"),
                    (_, Some(state::FreeHost::Dock)) => t!("free-hold-auto-dock"),
                    (_, None) => t!("free-hold-auto"),
                };
                this.child(
                    Button::new("free-hold")
                        .ghost()
                        .small()
                        .icon("icons/link.svg")
                        .label(label)
                        .tooltip("free-hold")
                        .on_click(move |_, window, cx| {
                            freeform::set_hold(scope, id, next, window, cx)
                        }),
                )
            })
            .child(
                Button::new("free-lock")
                    .ghost()
                    .small()
                    .icon("icons/lock.svg")
                    .selected(placement.locked)
                    .tooltip("free-lock")
                    .on_click(move |_, _, cx| {
                        freeform::commit(scope, cx, |layout| {
                            layout.set_locked(id, !placement.locked)
                        })
                    }),
            )
            .child(
                Button::new("free-hide")
                    .ghost()
                    .small()
                    .icon("icons/x.svg")
                    .label(t!("free-hide"))
                    .on_click(move |_, _, cx| {
                        freeform::commit(scope, cx, |layout| layout.set_visible(id, false));
                        freeform::select(None, cx);
                    }),
            )
            .into_any_element(),
    )
}

/// The saved layouts: a chip per preset that applies it, with a cross that forgets it, and the
/// name field with "Save layout as".
fn presets_row(layout: &state::FreeLayout, field: Entity<Input>, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let active = layout.preset.clone();
    let chips = layout.presets.keys().cloned().map(|name| {
        let on = active.as_deref() == Some(name.as_str());
        let apply = name.clone();
        let forget = name.clone();
        div()
            .flex()
            .items_center()
            .child(
                Button::new(SharedString::from(format!("free-preset-{name}")))
                    .small()
                    .map(|button| match on {
                        true => button.primary(),
                        false => button.ghost(),
                    })
                    .label(SharedString::from(name.clone()))
                    .on_click(move |_, _, cx| {
                        let apply = apply.clone();
                        let named = apply.clone();
                        freeform::commit(main::SCOPE, cx, move |layout| {
                            layout.apply_preset(&apply);
                        });
                        freeform::toast("toast-free-applied", Some(named), cx);
                    }),
            )
            .child(
                Button::new(SharedString::from(format!("free-preset-forget-{name}")))
                    .ghost()
                    .small()
                    .icon("icons/x.svg")
                    .tooltip("free-preset-forget")
                    .on_click(move |_, _, cx| {
                        let forget = forget.clone();
                        freeform::commit(main::SCOPE, cx, move |layout| {
                            layout.delete_preset(&forget)
                        });
                    }),
            )
    });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .child(
            div()
                .pr_1()
                .text_color(theme.muted_foreground)
                .text_size(theme.text(ui::Text::Small))
                .child(t!("free-presets")),
        )
        .children(chips)
        .child(div().w(px(150.)).child(field.clone()))
        .child(
            Button::new("free-preset-save")
                .small()
                .icon("icons/plus.svg")
                .label(t!("free-preset-save"))
                .on_click(move |_, _, cx| {
                    let typed = field.read(cx).text().trim().to_owned();
                    let name = match typed.is_empty() {
                        true => Kasana::global(cx)
                            .settings
                            .read(cx)
                            .free_layout(main::SCOPE)
                            .fresh_name(&i18n::lookup("free-preset-default", None)),
                        false => typed,
                    };
                    freeform::commit(main::SCOPE, cx, |layout| layout.save_preset(&name));
                    freeform::toast("toast-free-saved", Some(name), cx);
                    field.update(cx, |input, cx| input.set_text("", cx));
                }),
        )
        .into_any_element()
}

/// A hidden widget on the shelf. A click shows it where it belongs, a drag floats it where it is
/// let go.
fn widget_tile(spec: freeform::Spec, index: usize, count: usize, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let size = super::tile_size(cx);
    let name = i18n::lookup(spec.label, None);
    div()
        .id(SharedString::from(format!("edit-widget-{}", spec.id)))
        .role(Role::ListItem)
        .aria_label(name.clone())
        .aria_position_in_set(index + 1)
        .aria_size_of_set(count)
        .flex()
        .items_center()
        .justify_center()
        .min_w(size.width)
        .h(size.height)
        .px(theme.metrics.pad)
        .rounded(theme.radius)
        .border_1()
        .border_dashed()
        .border_color(theme.primary.opacity(0.6))
        .bg(theme.secondary)
        .text_color(theme.foreground)
        .text_size(theme.text(ui::Text::Small))
        .hover(|style| style.bg(theme.secondary_hover))
        .cursor_grab()
        .child(name)
        .on_mouse_down(MouseButton::Left, move |event, _, cx| {
            cx.stop_propagation();
            freeform::begin_shelf_drag(main::SCOPE, spec, event.position, cx);
        })
        .into_any_element()
}

/// One item of the shelf. A click puts it back in its usual slot, a drag takes it to the slot and
/// place the pointer aims at.
fn shelf_tile(item: Item, index: usize, count: usize, cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let name = i18n::lookup(label(item), None);
    let size = super::tile_size(cx);
    let held = lifted(item, cx) && !item.repeats();
    let lands = landing(item, cx);
    let tile = figure(item, Shape::Tile.pose(size, cx), 1., cx)
        .id(SharedString::from(format!("edit-shelf-{}", item.id())))
        .role(Role::ListItem)
        .aria_label(name)
        .aria_position_in_set(index + 1)
        .aria_size_of_set(count)
        .hover(|style| style.bg(theme.secondary_hover))
        .cursor_grab()
        .when(held, |this| this.invisible())
        .on_click(move |_, _, cx| super::show(item, cx));
    offered(item, size, tile)
        .children(landing_spot(item, Shape::Tile, None, cx))
        .when_some(lands, |this, shown| this.opacity(shown))
        .into_any_element()
}
