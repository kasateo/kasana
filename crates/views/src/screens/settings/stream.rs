use broadcast::{Accent, Align, Art, Face, Panel, Style, Vertical};
use gpui::accesskit::Role;
use gpui::prelude::*;
use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, Hsla, Pixels, SharedString, Window, div, px,
    relative, rgb,
};
use i18n::t;
use state::{Kasana, Outcome, StreamPage, StreamSettings, StreamState, Toasts};
use ui::{ActiveTheme as _, Artwork, Button, Label, OptionCard, Room, Switch, TabBar};

use super::rows::{Stepper, grid};
use super::{Group, Row, SettingsView, Slot};
use crate::shared::row_button::RowButton as _;

/// The colours offered for the progress and the words being sung.
const ACCENTS: [u32; 8] = [
    0xff_ff_ff, 0xff_5c_5c, 0xff_9f_43, 0xff_d1_3b, 0x52_d1_7c, 0x3e_b8_f0, 0x9b_7b_ff, 0xff_6f_b5,
];
const SWATCH: Pixels = px(22.);
/// How tall the miniature of a layout stands.
const MINIATURE: Pixels = px(92.);
/// The miniature's ground, its words and its letters, alike on every theme since the page looks
/// alike on all of them.
const GROUND: u32 = 0x0012_1316;
const LETTERS: u32 = 0xf4_f4_f5;
const FAINT: f32 = 0.42;
/// How thick a line of words draws in a miniature.
const STROKE: Pixels = px(4.);
const TITLE: Pixels = px(6.);

impl SettingsView {
    /// The page for streams: its address, how it looks and what it shows. Everything but the
    /// text file shapes the page, so it leaves while the page is off.
    pub(super) fn stream_groups(&self, cx: &App) -> Vec<Group> {
        let on = self.settings.read(cx).stream().page;
        let file = Group::untitled().rows([Slot::StreamFile]);
        if !on {
            return vec![file];
        }
        vec![
            Group::untitled().rows([Slot::StreamAddress]),
            Group::new("settings-stream-style")
                .cards(Slot::StreamStyle)
                .rows([
                    Slot::StreamPanel,
                    Slot::StreamOpacity,
                    Slot::StreamRadius,
                    Slot::StreamAccent,
                    Slot::StreamArt,
                    Slot::StreamFont,
                    Slot::StreamText,
                    Slot::StreamAlign,
                    Slot::StreamVertical,
                    Slot::StreamOptions,
                ]),
            file,
        ]
    }

    /// The switch at the page's title that starts and stops serving it.
    pub(super) fn stream_switch(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = self.settings.read(cx).stream().page;
        Switch::new("stream-page", on)
            .name(t!("settings-page-stream"))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.change_stream(move |stream| stream.page = !on, cx)
            }))
            .into_any_element()
    }

    fn change_stream(&mut self, change: impl FnOnce(&mut StreamSettings), cx: &mut Context<Self>) {
        self.settings
            .update(cx, |settings, cx| settings.change_stream(change, cx));
        self.remeasure(cx);
    }

    /// The address to give OBS, with the size of a source the layout fills and how many sources
    /// show it now.
    pub(super) fn stream_address_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let page = Kasana::global(cx).stream_page.clone();
        let (address, state, pages) = {
            let page = page.read(cx);
            (page.address(cx), page.state(), page.pages())
        };
        let stream = self.settings.read(cx).stream();
        let (width, height) = stream.style.size(stream.art, stream.lyrics);
        let title = t!("settings-stream-address");
        if state == StreamState::Busy {
            let move_on = Button::new("stream-port")
                .outline()
                .label(t!("settings-stream-port"))
                .on_click(move |_, _, cx| page.update(cx, |page, cx| page.move_port(cx)));
            return Row::new(title, move_on)
                .status(t!("settings-stream-busy", port = stream.port.to_string()))
                .into_any_element();
        }
        let copied = address.clone();
        let ready = state == StreamState::On;
        let controls = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap_2()
            .child(
                Button::new("stream-copy")
                    .outline()
                    .icon("icons/copy.svg")
                    .label(t!("common-copy"))
                    .on_click(move |_, _, cx| {
                        cx.write_clipboard(gpui::ClipboardKind::Standard, ClipboardItem::new_string(copied.clone()));
                        Toasts::show(Outcome::Done, "toast-stream-copied", cx);
                    }),
            )
            .child(
                Button::new("stream-preview")
                    .outline()
                    .icon("icons/external-link.svg")
                    .label(t!("settings-stream-preview"))
                    .disabled(!ready)
                    .on_click(move |_, _, cx| {
                        let preview = page.read(cx).preview(cx);
                        cx.open_url(&preview);
                    }),
            );
        let status = match pages {
            0 => t!(
                "settings-stream-size",
                width = width.to_string(),
                height = height.to_string()
            ),
            pages => t!("settings-stream-pages", count = pages),
        };
        Row::new(title, controls)
            .detail(t!("settings-stream-address-detail"))
            .status(format!("{address} · {status}").into())
            .into_any_element()
    }

    /// The layouts, each drawn small with the cover that plays now.
    pub(super) fn stream_style_row(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let stream = self.settings.read(cx).stream();
        let (chosen, panel) = (stream.style, stream.panel);
        let accent = match stream.accent {
            Accent::Cover => cx.theme().progress_bar,
            Accent::Fixed(color) => rgb(color).into(),
        };
        let cover = self
            .playback
            .read(cx)
            .shown_track(cx)
            .and_then(|track| track.cover)
            .map(SharedString::from);
        // five layouts keep to one row wherever four cards would
        let across = Style::ALL.len() as u16;
        let cards = grid(across, window, cx);
        let cards = match super::Layout::of(window, cx).room() {
            Room::Roomy => cards.grid_cols(across),
            _ => cards,
        };
        cards
            .children(Style::ALL.map(|style| {
                OptionCard::new(("stream-style", style as usize))
                    .thumb(miniature(style, panel, accent, cover.clone(), cx))
                    .thumb_height(MINIATURE)
                    .label(i18n::lookup(
                        &format!("settings-stream-style-{}", style.id()),
                        None,
                    ))
                    .selected(style == chosen)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_stream(|stream| stream.style = style, cx)
                    }))
            }))
            .into_any_element()
    }

    pub(super) fn stream_panel_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.settings.read(cx).stream().panel;
        let choices = TabBar::segmented(
            "stream-panel",
            Panel::ALL.map(|panel| {
                let label = format!("settings-stream-panel-{}", panel.id());
                (panel, i18n::lookup(&label, None))
            }),
            current,
            cx.listener(|this, choice: &Panel, _, cx| {
                let choice = *choice;
                this.change_stream(|stream| stream.panel = choice, cx)
            }),
        )
        .flex_none();
        Row::tabs(t!("settings-stream-panel"), choices).into_any_element()
    }

    pub(super) fn stream_align_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.settings.read(cx).stream().align;
        let choices = TabBar::segmented(
            "stream-align",
            Align::ALL.map(|align| {
                let label = format!("settings-stream-align-{}", align.id());
                (align, i18n::lookup(&label, None))
            }),
            current,
            cx.listener(|this, choice: &Align, _, cx| {
                let choice = *choice;
                this.change_stream(|stream| stream.align = choice, cx)
            }),
        )
        .flex_none();
        Row::tabs(t!("settings-stream-align"), choices).into_any_element()
    }

    pub(super) fn stream_vertical_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.settings.read(cx).stream().vertical;
        let choices = TabBar::segmented(
            "stream-vertical",
            Vertical::ALL.map(|choice| {
                let label = format!("settings-stream-vertical-{}", choice.id());
                (choice, i18n::lookup(&label, None))
            }),
            current,
            cx.listener(|this, choice: &Vertical, _, cx| {
                let choice = *choice;
                this.change_stream(|stream| stream.vertical = choice, cx)
            }),
        )
        .flex_none();
        Row::tabs(t!("settings-stream-vertical"), choices).into_any_element()
    }

    pub(super) fn stream_font_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.settings.read(cx).stream().font;
        let choices = TabBar::segmented(
            "stream-font",
            Face::ALL.map(|choice| {
                let label = format!("settings-stream-font-{}", choice.id());
                (choice, i18n::lookup(&label, None))
            }),
            current,
            cx.listener(|this, choice: &Face, _, cx| {
                let choice = *choice;
                this.change_stream(|stream| stream.font = choice, cx)
            }),
        )
        .flex_none();
        Row::tabs(t!("settings-stream-font"), choices).into_any_element()
    }

    pub(super) fn stream_art_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = self.settings.read(cx).stream().art;
        let choices = TabBar::segmented(
            "stream-art",
            Art::ALL.map(|choice| {
                let label = format!("settings-stream-art-{}", choice.id());
                (choice, i18n::lookup(&label, None))
            }),
            current,
            cx.listener(|this, choice: &Art, _, cx| {
                let choice = *choice;
                this.change_stream(|stream| stream.art = choice, cx)
            }),
        )
        .flex_none();
        Row::tabs(t!("settings-stream-art"), choices).into_any_element()
    }

    pub(super) fn stream_opacity_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let now = self.settings.read(cx).stream().opacity;
        self.stream_stepper(
            "settings-stream-opacity",
            ["stream-opacity-less", "stream-opacity-more"],
            (now, 0, 100, 10),
            "%",
            |stream, wanted| stream.opacity = wanted,
            cx,
        )
    }

    pub(super) fn stream_radius_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let now = self.settings.read(cx).stream().radius;
        self.stream_stepper(
            "settings-stream-radius",
            ["stream-radius-less", "stream-radius-more"],
            (now, 0, 40, 2),
            "",
            |stream, wanted| stream.radius = wanted,
            cx,
        )
    }

    pub(super) fn stream_text_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let now = self.settings.read(cx).stream().text;
        self.stream_stepper(
            "settings-stream-text",
            ["stream-text-less", "stream-text-more"],
            (now, 70, 130, 5),
            "%",
            |stream, wanted| stream.text = wanted,
            cx,
        )
    }

    /// One number of the page's look with a button for less and one for more.
    fn stream_stepper(
        &self,
        title: &'static str,
        ids: [&'static str; 2],
        (now, least, most, by): (u8, u8, u8, u8),
        unit: &'static str,
        set: fn(&mut StreamSettings, u8),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let written = |value: u8| SharedString::from(format!("{value}{unit}"));
        let less = (now > least).then(|| now.saturating_sub(by).max(least));
        let more = (now < most).then(|| now.saturating_add(by).min(most));
        let name = i18n::lookup(title, None);
        let stepper = Stepper::new(
            Label::new(written(now))
                .steady([written(least), written(most)])
                .spoken(ids[0]),
            [
                (ids[0], t!("settings-stream-less"), less),
                (ids[1], t!("settings-stream-more"), more),
            ],
        )
        .group(title, name.clone())
        .on_step(cx.listener(move |this, wanted: &u8, _, cx| {
            let wanted = *wanted;
            this.change_stream(|stream| set(stream, wanted), cx)
        }));
        Row::new(name, stepper).into_any_element()
    }

    /// What the page shows of the song and how the box around it is drawn.
    pub(super) fn stream_options(&self, cx: &mut Context<Self>) -> AnyElement {
        type Part = (
            &'static str,
            fn(&StreamSettings) -> bool,
            fn(&mut StreamSettings, bool),
        );
        const PARTS: [Part; 9] = [
            ("lyrics", |s| s.lyrics, |s, on| s.lyrics = on),
            (
                "visualizer",
                |s| s.visualizer,
                |s, on| s.visualizer = on,
            ),
            ("artist", |s| s.artist, |s, on| s.artist = on),
            ("progress", |s| s.progress, |s, on| s.progress = on),
            ("times", |s| s.times, |s, on| s.times = on),
            ("border", |s| s.border, |s, on| s.border = on),
            ("motion", |s| s.motion, |s, on| s.motion = on),
            ("mirror", |s| s.mirror, |s, on| s.mirror = on),
            ("hides", |s| s.hides, |s, on| s.hides = on),
        ];
        let stream = self.settings.read(cx).stream().clone();
        let chips: Vec<AnyElement> = PARTS
            .into_iter()
            .map(|(name, read, set)| {
                let on = read(&stream);
                let label = i18n::lookup(&format!("settings-stream-{name}"), None);
                Button::new(name)
                    .chip(label, None, on, cx)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change_stream(|stream| set(stream, !on), cx)
                    }))
                    .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(chips)
            .into_any_element()
    }

    /// The colour of the cover, as a chip, or one of a few fixed ones.
    pub(super) fn stream_accent_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = *cx.theme();
        let current = self.settings.read(cx).stream().accent;
        let own = Button::new("stream-accent-cover")
            .icon("icons/disc-3.svg")
            .chip(
                t!("settings-stream-accent-cover"),
                None,
                current == Accent::Cover,
                cx,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.change_stream(|stream| stream.accent = Accent::Cover, cx)
            }));
        let swatches = ACCENTS.map(|color| {
            let accent = Accent::Fixed(color);
            div()
                .id(("stream-accent", color as usize))
                .role(Role::RadioButton)
                .aria_label(accent.written())
                .aria_selected(accent == current)
                .size(SWATCH)
                .flex_none()
                .rounded(theme.radius)
                .bg(rgb(color))
                .border_2()
                .border_color(match accent == current {
                    true => theme.foreground,
                    false => theme.border,
                })
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_stream(|stream| stream.accent = accent, cx)
                }))
        });
        let choices = div()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap_2()
            .child(own)
            .children(swatches);
        Row::new(t!("settings-stream-accent"), choices).into_any_element()
    }

    /// The text file with the song, for a studio that reads one.
    pub(super) fn stream_file_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = self.settings.read(cx).stream().file;
        let show = on.then(|| {
            Button::new("stream-file-show")
                .outline()
                .label(t!("song-show-in-folder"))
                .on_click(|_, _, cx| cx.reveal_path(&StreamPage::file()))
        });
        let title = t!("settings-stream-file");
        let switch =
            Switch::new("stream-file", on)
                .name(title.clone())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_stream(|stream| stream.file = !on, cx)
                }));
        let controls = div()
            .flex()
            .items_center()
            .gap_3()
            .children(show)
            .child(switch);
        Row::new(title, controls)
            .detail(t!("settings-stream-file-detail"))
            .into_any_element()
    }
}

/// A layout drawn small: the cover, lines for the words and the progress where the page puts
/// them, on the ground the panel gives it.
fn miniature(
    style: Style,
    panel: Panel,
    accent: Hsla,
    cover: Option<SharedString>,
    cx: &App,
) -> Div {
    let theme = *cx.theme();
    let (ground, letters): (Option<Hsla>, Hsla) = match panel {
        Panel::Dark => (Some(rgb(GROUND).into()), rgb(LETTERS).into()),
        Panel::Cover => (
            Some(accent.blend(gpui::black().opacity(0.78))),
            rgb(LETTERS).into(),
        ),
        Panel::Light => (Some(rgb(LETTERS).into()), rgb(GROUND).into()),
        Panel::Clear => (None, theme.foreground),
    };
    let stroke = |share: f32, height: Pixels, color: Hsla| {
        div()
            .w(relative(share))
            .h(height)
            .rounded(px(1.5))
            .bg(color)
    };
    let quiet = letters.opacity(FAINT);
    let art = |side: Pixels| match &cover {
        Some(url) => Artwork::new(Some(url.clone()))
            .size(side)
            .corner_radius(px(0.))
            .into_any_element(),
        None => div()
            .size(side)
            .flex_none()
            .bg(letters.opacity(0.16))
            .into_any_element(),
    };
    let base = || {
        div()
            .overflow_hidden()
            .rounded(px(3.))
            .when_some(ground, |this, ground| this.bg(ground))
            .border_1()
            .border_color(match ground {
                Some(_) => theme.border,
                None => theme.border.opacity(0.),
            })
    };
    let words = |title: f32, artist: f32| {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(5.))
            .child(stroke(title, TITLE, letters))
            .child(stroke(artist, STROKE, quiet))
    };
    let progress = || {
        div()
            .w_full()
            .h(px(2.))
            .bg(letters.opacity(0.16))
            .child(div().h_full().w(relative(0.55)).bg(accent))
    };
    let sheet = match style {
        Style::Card => base()
            .w(relative(0.82))
            .flex()
            .child(art(px(40.)))
            .child(words(0.8, 0.5).px(px(8.)).child(progress())),
        Style::Strip => base()
            .w(relative(0.94))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(art(px(20.)))
                    .child(words(0.7, 0.45).gap(px(3.)).px(px(6.)))
                    .child(div().flex_1().pr(px(6.)).child(stroke(0.9, STROKE, accent))),
            )
            .child(progress()),
        Style::Cover => base()
            .flex()
            .flex_col()
            .child(art(px(46.)))
            .child(words(0.85, 0.55).gap(px(3.)).px(px(5.)).py(px(6.))),
        Style::Words => base().w(relative(0.7)).px(px(8.)).py(px(10.)).child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(stroke(0.95, px(9.), letters))
                .child(stroke(0.55, STROKE, quiet))
                .child(progress()),
        ),
        Style::Karaoke => base().w(relative(0.86)).px(px(8.)).py(px(10.)).child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(7.))
                .child(stroke(0.5, STROKE, quiet))
                .child(
                    div()
                        .w(relative(0.9))
                        .h(px(9.))
                        .flex()
                        .gap(px(4.))
                        .child(stroke(0.34, px(9.), accent))
                        .child(stroke(0.24, px(9.), accent))
                        .child(stroke(0.42, px(9.), quiet)),
                )
                .child(stroke(0.6, STROKE, quiet)),
        ),
    };
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(sheet)
}
