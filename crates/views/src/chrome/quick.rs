//! The quick dialogs a shortcut opens from anywhere: jump to a time in the playing track, and the
//! list of every keyboard shortcut. `state::Quick` says which is open, and this only draws it.

use gpui::prelude::*;
use gpui::{App, Context, Entity, Focusable as _, Render, SharedString, Window, div, px};
use i18n::t;
use input::Section;
use logic::clock::{format_clock, parse_clock};
use state::{Kasana, Quick, QuickDialog};
use ui::{ActiveTheme as _, Button, Field, Form, Input, Kbd, Modal, ModalFocus, Text};

use crate::shared::overlay::Overlay;

/// How many covers wide the jump dialog is.
const JUMP_WIDTH: f32 = 2.5;
/// How many covers wide the shortcut list is.
const KEYS_WIDTH: f32 = 3.5;
/// How tall the shortcut list grows before it scrolls, in covers.
const KEYS_HEIGHT: f32 = 3.5;

/// Takes a time such as `1:23` and seeks the playing track there.
pub(crate) struct JumpToTime {
    quick: Entity<Quick>,
    time: Entity<Input>,
    focus: ModalFocus,
}

impl JumpToTime {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let quick = Quick::shared(cx);
        cx.observe(&quick, |_, _, cx| cx.notify()).detach();
        let time = cx.new(|cx| Input::new("quick-jump-hint", cx));
        cx.observe(&time, |_, _, cx| cx.notify()).detach();
        Self {
            quick,
            time,
            focus: ModalFocus::new(cx),
        }
    }

    fn shown(&self, cx: &App) -> bool {
        self.quick.read(cx).open() == Some(QuickDialog::Jump)
    }

    /// The position typed, kept inside the playing track, or `None` when it reads as no time or
    /// nothing plays.
    fn wanted(&self, cx: &App) -> Option<std::time::Duration> {
        let (_, total) = Kasana::global(cx).playback.read(cx).shown_time(cx);
        if total.is_zero() {
            return None;
        }
        parse_clock(self.time.read(cx).text()).map(|position| position.min(total))
    }

    fn jump(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(position) = self.wanted(cx) else {
            return;
        };
        let playback = Kasana::global(cx).playback.clone();
        playback.update(cx, |playback, cx| playback.seek(position, cx));
        self.close(window, cx);
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.release(window, cx);
        self.time.update(cx, |input, cx| input.set_text("", cx));
        self.quick.update(cx, |quick, cx| quick.close(cx));
    }
}

impl Overlay for JumpToTime {
    fn open(&self, _: &Window, cx: &App) -> bool {
        self.shown(cx)
    }
}

impl Render for JumpToTime {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.shown(cx) {
            if self.focus.leave(window, cx) {
                let time = self.time.clone();
                window.defer(cx, move |_, cx| {
                    time.update(cx, |input, cx| input.set_text("", cx))
                });
            }
            return div().into_any_element();
        }
        let target = self.time.read(cx).focus_handle(cx);
        self.focus.enter_with(&target, window, cx);

        let (position, total) = Kasana::global(cx).playback.read(cx).shown_time(cx);
        let detail = match total.is_zero() {
            true => t!("quick-jump-nothing"),
            false => t!(
                "quick-jump-detail",
                position = format_clock(position),
                total = format_clock(total)
            ),
        };
        let ready = self.wanted(cx).is_some();

        Modal::new("quick-jump", t!("quick-jump-title"))
            .focus(self.focus.handle())
            .w(cx.theme().metrics.cover * JUMP_WIDTH)
            .detail(detail)
            .child(Form::new("quick-jump-form").field(Field::new(&self.time, cx)))
            .action(
                Button::new("cancel-quick-jump")
                    .ghost()
                    .label(t!("common-cancel"))
                    .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
            )
            .action(
                Button::new("confirm-quick-jump")
                    .primary()
                    .disabled(!ready)
                    .label(t!("quick-jump-confirm"))
                    .on_click(cx.listener(|this, _, window, cx| this.jump(window, cx))),
            )
            .on_dismiss(cx.listener(|this, _, window, cx| this.close(window, cx)))
            .on_submit(cx.listener(|this, _, window, cx| this.jump(window, cx)))
            .into_any_element()
    }
}

/// Every keyboard shortcut with the keys it has now, grouped the way Settings groups them.
pub(crate) struct ShortcutSheet {
    quick: Entity<Quick>,
    focus: ModalFocus,
}

impl ShortcutSheet {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let quick = Quick::shared(cx);
        cx.observe(&quick, |_, _, cx| cx.notify()).detach();
        Self {
            quick,
            focus: ModalFocus::new(cx),
        }
    }

    fn shown(&self, cx: &App) -> bool {
        self.quick.read(cx).open() == Some(QuickDialog::Shortcuts)
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.release(window, cx);
        self.quick.update(cx, |quick, cx| quick.close(cx));
    }
}

impl Overlay for ShortcutSheet {
    fn open(&self, _: &Window, cx: &App) -> bool {
        self.shown(cx)
    }
}

impl Render for ShortcutSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.shown(cx) {
            self.focus.leave(window, cx);
            return div().into_any_element();
        }
        self.focus.enter(window, cx);

        let theme = *cx.theme();
        let chosen = Kasana::global(cx).settings.read(cx).keybinds().clone();
        let mut list = div()
            .id("quick-shortcuts-list")
            .flex()
            .flex_col()
            .gap(px(14.))
            .max_h(theme.metrics.cover * KEYS_HEIGHT)
            .overflow_y_scroll();
        for section in Section::ALL {
            let mut group = div().flex().flex_col().gap(px(6.)).child(
                div()
                    .text_color(theme.muted_foreground)
                    .text_size(theme.text(Text::Small))
                    .child(i18n::lookup(section.key(), None)),
            );
            for shortcut in input::shortcuts().filter(|shortcut| shortcut.section == section) {
                let keys = input::shown(shortcut.id, &chosen);
                group = group.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .child(
                            div()
                                .text_color(theme.foreground)
                                .child(i18n::lookup(shortcut.key, None)),
                        )
                        .child(match keys {
                            Some(keys) => Kbd::new(SharedString::from(keys)).into_any_element(),
                            None => div()
                                .text_color(theme.muted_foreground)
                                .child(t!("keybinds-none"))
                                .into_any_element(),
                        }),
                );
            }
            list = list.child(group);
        }

        Modal::new("quick-shortcuts", t!("quick-shortcuts-title"))
            .focus(self.focus.handle())
            .w(theme.metrics.cover * KEYS_WIDTH)
            .detail(t!("quick-shortcuts-detail"))
            .child(list)
            .action(
                Button::new("close-quick-shortcuts")
                    .primary()
                    .label(t!("quick-shortcuts-close"))
                    .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
            )
            .on_dismiss(cx.listener(|this, _, window, cx| this.close(window, cx)))
            .on_submit(cx.listener(|this, _, window, cx| this.close(window, cx)))
            .into_any_element()
    }
}
