use gpui::prelude::*;
use gpui::{AnyElement, App, Context, SharedString, div};
use i18n::t;
use state::{AppSettings, CardBackdrop, FullscreenControlsAutohide, SideTab, TrackCard};
use ui::{Button, Knob, Label, MenuItem, Picker, Switch, Tuning, VisualizerStyle};

use super::rows::Stepper;
use super::{Group, Row, SettingsView, Slot};
use crate::shared::row_button::RowButton as _;

/// The views of the fullscreen player the visualizer can be drawn in, with the id each one's
/// menu item goes by and the key of its name. `None` is the cover alone.
const SCREENS: [(Option<SideTab>, &str, &str); 3] = [
    (None, "visualizer-screen-cover", "fullscreen-artwork"),
    (
        Some(SideTab::Lyrics),
        "visualizer-screen-lyrics",
        "lyrics-title",
    ),
    (
        Some(SideTab::Queue),
        "visualizer-screen-queue",
        "queue-title",
    ),
];
const AUTOHIDE: &str = "fullscreen-controls-autohide";
const VISUALIZER: &str = "visualizer";
const CARD_CONTENT: &str = "card-content-picker";
const CARD_BACKDROP: &str = "card-backdrop";
/// How many percent one press of a stepper turns.
const TURN: u16 = 10;

impl SettingsView {
    /// The Now playing page, which stands beside its preview where the column has room: what
    /// fills the view and how the spectrum draws, then how the controls and the window behave.
    /// The preview shows every choice, so none needs a picture of its own.
    pub(super) fn now_playing_groups(&self, cx: &App) -> Vec<Group> {
        let settings = self.settings.read(cx);
        let style = settings.visualizer_style();
        let card = settings.track_card();
        let enabled = settings.lyrics_enabled();
        let lyrics = card.lyrics && enabled;
        let tuned = settings.visualizer_tuning(style) != Tuning::default();
        let when = |shown: bool, slot: Slot| shown.then_some(slot);
        vec![
            Group::untitled()
                .rows([Slot::Ambient, Slot::Visualizer])
                .rows(style.knobs().iter().copied().map(Slot::VisualizerKnob))
                .rows(when(tuned, Slot::VisualizerReset))
                .rows(when(style.shown(), Slot::VisualizerScreens))
                .rows(when(style.shown(), Slot::VisualizerAbsolute)),
            Group::untitled()
                .rows([Slot::TrackCard])
                .rows(when(card.shown, Slot::CardOnTop))
                .rows(when(card.shown && enabled, Slot::CardContent))
                .rows(when(card.shown && lyrics, Slot::CardText))
                .rows(when(
                    card.shown && lyrics && style.shown(),
                    Slot::CardBehind,
                ))
                .rows(when(card.shown, Slot::CardBackdrop))
                .rows(when(
                    card.shown && card.backdrop != CardBackdrop::Clear,
                    Slot::CardOpacity,
                ))
                .rows(when(card.shown, Slot::CardInfo))
                .rows(when(card.shown, Slot::CardButtons)),
            Group::untitled().rows([Slot::FullscreenControlsAutohide, Slot::OsFullscreen]),
        ]
    }

    /// The fullscreen background sampled from the cover and its drift, as two chips. It carries
    /// the cover's hues itself, so fullscreen tints from the artwork with the adaptive theme off
    /// as well. The drift needs the field, so its chip is held while the field is off.
    pub(super) fn ambient_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let settings = self.settings.read(cx);
        let ambient = settings.ambient();
        let motion = settings.ambient_motion();
        let slide = settings.track_transition();

        let field = Button::new("ambient")
            .icon("icons/palette.svg")
            .chip(
                t!("settings-ambient-short"),
                Some(t!("settings-ambient")),
                ambient,
                cx,
            )
            .tooltip("settings-ambient-detail")
            .on_click(cx.listener(move |this, _, _, cx| {
                this.settings
                    .update(cx, |settings, cx| settings.set_ambient(!ambient, cx));
            }));
        let drift = Button::new("ambient-motion")
            .icon("icons/loader-circle.svg")
            .chip(
                t!("settings-ambient-motion-short"),
                Some(t!("settings-ambient-motion")),
                motion && ambient,
                cx,
            )
            .disabled(!ambient)
            .tooltip("settings-ambient-motion-detail")
            .on_click(cx.listener(move |this, _, _, cx| {
                this.settings
                    .update(cx, |settings, cx| settings.set_ambient_motion(!motion, cx));
            }));

        let titles = Button::new("track-transition")
            .icon("icons/loader-circle.svg")
            .chip(
                t!("settings-track-transition-short"),
                Some(t!("settings-track-transition")),
                slide,
                cx,
            )
            .tooltip("settings-track-transition-detail")
            .on_click(cx.listener(move |this, _, _, cx| {
                this.settings
                    .update(cx, |settings, cx| settings.set_track_transition(!slide, cx));
            }));

        // Custom: the fullscreen layout editor.
        let editing = state::EditMode::is_on(cx);
        let edit = Button::new("fullscreen-edit-layout")
            .icon("icons/pencil.svg")
            .chip(
                t!("settings-fs-edit-short"),
                Some(t!("settings-fs-edit")),
                editing,
                cx,
            )
            .tooltip("settings-fs-edit-detail")
            .on_click(|_, _, cx| state::EditMode::toggle(cx));
        let stock = self.settings.read(cx).fullscreen_layout().is_stock();
        let reset = Button::new("fullscreen-reset-layout")
            .icon("icons/undo-2.svg")
            .chip(
                t!("settings-fs-reset-short"),
                Some(t!("settings-fs-reset")),
                false,
                cx,
            )
            .disabled(stock)
            .tooltip("settings-fs-reset-detail")
            .on_click(cx.listener(|this, _, _, cx| {
                this.settings
                    .update(cx, |settings, cx| settings.reset_fullscreen_layout(cx));
            }));

        Row::new(
            t!("settings-group-background"),
            div()
                .flex()
                .items_center()
                .gap_2()
                .children([field, drift, titles, edit, reset]),
        )
        .into_any_element()
    }

    /// How the spectrum is drawn behind the fullscreen artwork, off included, as a picker,
    /// which keeps the row narrow enough to stand beside the preview in every language. The
    /// preview beside it shows the style chosen. While Soloist plays Spotify a red warning
    /// stands before the picker, saying the moment the pointer reaches it that the visualizer
    /// follows local files only, since Soloist's sound never passes through Kasana.
    pub(super) fn visualizer_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let chosen = self.settings.read(cx).visualizer_style();

        let picker = Picker::new(VISUALIZER, &self.popovers, chosen.label())
            .width(Picker::NARROW)
            .items(VisualizerStyle::ALL.map(|style| {
                MenuItem::new(style.id(), style.label())
                    .selected(style == chosen)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings
                            .update(cx, |settings, cx| settings.set_visualizer_style(style, cx));
                        this.popovers.close();
                        cx.notify();
                    }))
            }));

        let row = Row::picker(t!("settings-visualizer"), picker);
        match self.local_only(cx) {
            Some(note) => row.warning(note),
            None => row,
        }
        .into_any_element()
    }

    /// Which views of the fullscreen player draw the visualizer. The menu stays open so several
    /// can be flipped in a row.
    pub(super) fn visualizer_screens_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let screens = self.settings.read(cx).visualizer_screens();
        let picker = Picker::new(
            "visualizer-screens",
            &self.popovers,
            t!("settings-visualizer-screens-pick"),
        )
        .width(Picker::NARROW)
        .sticky()
        .items(SCREENS.map(|(panel, id, name)| {
            let shown = screens.contains(panel);
            MenuItem::new(id, i18n::lookup(name, None))
                .selected(shown)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings.update(cx, |settings, cx| {
                        settings.set_visualizer_screen(panel, !shown, cx);
                    });
                    cx.notify();
                }))
        }));

        Row::picker(t!("settings-visualizer-screens"), picker).into_any_element()
    }

    pub(super) fn track_card_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let card = self.settings.read(cx).track_card();
        Row::new(
            t!("settings-track-card"),
            Switch::new("track-card-shown", card.shown).on_click(cx.listener(
                move |this, _, _, cx| {
                    let shown = !card.shown;
                    this.settings.update(cx, |settings, cx| {
                        settings.set_track_card(TrackCard { shown, ..card }, cx)
                    });
                },
            )),
        )
        .into_any_element()
    }

    /// A percent between a button that lowers it and one that raises it, a step of `TURN` each.
    pub(super) fn percent_row(
        &self,
        id: String,
        title: SharedString,
        percent: u16,
        (least, most): (u16, u16),
        apply: impl Fn(&mut AppSettings, u16, &mut Context<AppSettings>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shown = |percent: u16| t!("unit-percent", value = i64::from(percent));
        let lower = percent.saturating_sub(TURN).max(least);
        let higher = (percent + TURN).min(most);
        let actions = Stepper::new(
            Label::new(shown(percent))
                .steady([shown(least), shown(most)])
                .spoken(SharedString::from(format!("{id}-value"))),
            [
                (
                    SharedString::from(format!("{id}-less")),
                    t!("settings-visualizer-knob-less"),
                    (lower != percent).then_some(lower),
                ),
                (
                    SharedString::from(format!("{id}-more")),
                    t!("settings-visualizer-knob-more"),
                    (higher != percent).then_some(higher),
                ),
            ],
        )
        .group(SharedString::from(id), title.clone())
        .on_step(cx.listener(move |this, wanted: &u16, _, cx| {
            this.settings
                .update(cx, |settings, cx| apply(settings, *wanted, cx));
            cx.notify();
        }));
        Row::new(title, actions).into_any_element()
    }

    /// One knob of the visualizer chosen now. Each style keeps its own.
    pub(super) fn visualizer_knob_row(&self, knob: Knob, cx: &mut Context<Self>) -> AnyElement {
        let settings = self.settings.read(cx);
        let style = settings.visualizer_style();
        let percent = settings.visualizer_tuning(style).percent(knob);
        self.percent_row(
            format!("visualizer-{}", knob.id()),
            knob.label(),
            percent,
            knob.range(),
            move |settings, percent, cx| settings.set_visualizer_knob(style, knob, percent, cx),
            cx,
        )
    }

    pub(super) fn visualizer_reset_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let style = self.settings.read(cx).visualizer_style();
        Row::new(
            t!("settings-visualizer-reset"),
            Button::new("visualizer-reset")
                .label(t!("settings-visualizer-reset-action"))
                .small()
                .outline()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings
                        .update(cx, |settings, cx| settings.reset_visualizer(style, cx));
                    cx.notify();
                })),
        )
        .into_any_element()
    }

    /// Changes the track card's settings by `change`.
    fn change_card(&self, change: impl FnOnce(&mut TrackCard), cx: &mut Context<Self>) {
        self.settings.update(cx, |settings, cx| {
            let mut card = settings.track_card();
            change(&mut card);
            settings.set_track_card(card, cx);
        });
        cx.notify();
    }

    /// A switch over the one part of the track card `of` names.
    pub(super) fn card_switch_row(
        &self,
        id: &'static str,
        title: SharedString,
        of: fn(&mut TrackCard) -> &mut bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = *of(&mut self.settings.read(cx).track_card());
        Row::switch(
            title,
            Switch::new(id, on).on_click(cx.listener(move |this, _, _, cx| {
                this.change_card(|card| *of(card) = !on, cx);
            })),
        )
        .into_any_element()
    }

    pub(super) fn card_content_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let lyrics = self.settings.read(cx).track_card().lyrics;
        let name = |lyrics: bool| match lyrics {
            true => t!("track-card-lyrics"),
            false => t!("track-card-visualizer"),
        };
        let picker = Picker::new(CARD_CONTENT, &self.popovers, name(lyrics))
            .width(Picker::NARROW)
            .items(
                [(true, "card-lyrics"), (false, "card-visualizer")].map(|(choice, id)| {
                    MenuItem::new(id, name(choice))
                        .selected(choice == lyrics)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.change_card(|card| card.lyrics = choice, cx);
                            this.popovers.close();
                        }))
                }),
            );
        Row::picker(t!("settings-card-content"), picker).into_any_element()
    }

    pub(super) fn card_backdrop_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let chosen = self.settings.read(cx).track_card().backdrop;
        let picker = Picker::new(
            CARD_BACKDROP,
            &self.popovers,
            i18n::lookup(chosen.key(), None),
        )
        .width(Picker::NARROW)
        .items(CardBackdrop::ALL.map(|choice| {
            MenuItem::new(choice.id(), i18n::lookup(choice.key(), None))
                .selected(choice == chosen)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.change_card(|card| card.backdrop = choice, cx);
                    this.popovers.close();
                }))
        }));
        Row::picker(t!("settings-card-backdrop"), picker).into_any_element()
    }

    pub(super) fn card_opacity_row(&self, cx: &mut Context<Self>) -> AnyElement {
        self.card_percent_row(
            "card-opacity",
            t!("settings-card-opacity"),
            (10, 100),
            |card| &mut card.opacity,
            cx,
        )
    }

    pub(super) fn card_text_row(&self, cx: &mut Context<Self>) -> AnyElement {
        self.card_percent_row(
            "card-text",
            t!("settings-card-text"),
            (50, 200),
            |card| &mut card.text,
            cx,
        )
    }

    /// A share of the track card `of` names, stepped in percent.
    fn card_percent_row(
        &self,
        id: &'static str,
        title: SharedString,
        range: (u16, u16),
        of: fn(&mut TrackCard) -> &mut f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let share = *of(&mut self.settings.read(cx).track_card());
        self.percent_row(
            id.to_owned(),
            title,
            (share * 100.).round() as u16,
            range,
            move |settings, percent, cx| {
                let mut card = settings.track_card();
                *of(&mut card) = f32::from(percent) / 100.;
                settings.set_track_card(card, cx);
            },
            cx,
        )
    }

    pub(super) fn visualizer_absolute_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = self.settings.read(cx).visualizer_absolute();

        Row::switch(
            t!("settings-visualizer-absolute"),
            Switch::new("visualizer-absolute", on).on_click(cx.listener(move |this, _, _, cx| {
                this.settings
                    .update(cx, |settings, cx| settings.set_visualizer_absolute(!on, cx));
            })),
        )
        .into_any_element()
    }

    /// When the fullscreen controls step aside, as a picker, which keeps the row narrow enough to
    /// stand beside the preview.
    pub(super) fn fullscreen_controls_autohide_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let chosen = self.settings.read(cx).fullscreen_controls_autohide();

        let picker = Picker::new(AUTOHIDE, &self.popovers, i18n::lookup(chosen.key(), None))
            .width(Picker::NARROW)
            .items(FullscreenControlsAutohide::ALL.map(|choice| {
                MenuItem::new(choice.id(), i18n::lookup(choice.key(), None))
                    .selected(choice == chosen)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.update(cx, |settings, cx| {
                            settings.set_fullscreen_controls_autohide(choice, cx)
                        });
                        this.popovers.close();
                        cx.notify();
                    }))
            }));

        Row::picker(t!("settings-fullscreen-controls-autohide"), picker).into_any_element()
    }

    pub(super) fn os_fullscreen_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = self.settings.read(cx).os_fullscreen();

        Row::switch(
            t!("settings-os-fullscreen"),
            Switch::new("os-fullscreen", on).on_click(cx.listener(move |this, _, _, cx| {
                this.settings
                    .update(cx, |settings, cx| settings.set_os_fullscreen(!on, cx));
            })),
        )
        .into_any_element()
    }
}
