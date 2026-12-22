//! Custom build: the Appearance rows for density, a custom corner radius and an accent colour.
//! They write into `[appearance]` and redraw the theme live. Changed from upstream Kasana.

use gpui::accesskit::Role;
use gpui::prelude::*;
use gpui::{AnyElement, Context, Hsla, Pixels, SharedString, div, px, rgb};
use i18n::t;
use ui::{ActiveTheme as _, Density, Label, Look, Theme};

use super::Row;
use super::SettingsView;
use super::rows::Stepper;

/// The accents offered as swatches, as `#rrggbb`.
const ACCENTS: [&str; 12] = [
    "#e5484d", "#f76b15", "#f5b301", "#46a758", "#12a594", "#3e9bf0", "#6e56cf", "#d6409f",
    "#ff8fab", "#a0a0a0", "#c8a97e", "#7ee787",
];
/// The side of a swatch.
const SWATCH: Pixels = px(22.);
const MAX_RADIUS: f32 = 24.;
const RADIUS_STEP: f32 = 2.;

impl SettingsView {
    /// How roomy the interface is: compact, comfortable or spacious.
    pub(super) fn density_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let look = self.look(cx);
        let current = self.settings.read(cx).density();

        let choices = ui::TabBar::segmented(
            "density",
            Density::ALL.map(|density| (density, density.label())),
            current,
            cx.listener(move |this, density: &Density, _, cx| {
                let density = *density;
                this.settings
                    .update(cx, |settings, cx| settings.set_density(density, cx));
                let overrides = this.settings.read(cx).theme_overrides();
                Theme::set(Look { ..look }, &overrides, cx);
                cx.notify();
            }),
        )
        .flex_none();

        Row::tabs(t!("settings-density"), choices).into_any_element()
    }

    /// A corner radius in pixels that overrides the presets, stepped by two.
    pub(super) fn radius_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let look = self.look(cx);
        let settings = self.settings.read(cx);
        let radius = settings
            .custom_radius()
            .unwrap_or_else(|| look.rounding.radius() / px(1.));
        let custom = settings.custom_radius().is_some();
        let step = |delta: f32| {
            let wanted = (radius + delta).clamp(0., MAX_RADIUS);
            (wanted != radius || !custom).then_some(wanted)
        };
        let text: SharedString = format!("{radius:.0} px").into();

        let stepper = Stepper::new(
            Label::new(text).steady([SharedString::from("24 px")]).spoken("settings-radius-value"),
            [
                ("radius-smaller", t!("settings-radius-smaller"), step(-RADIUS_STEP)),
                ("radius-larger", t!("settings-radius-larger"), step(RADIUS_STEP)),
            ],
        )
        .group("settings-radius", t!("settings-radius"))
        .on_step(cx.listener(move |this, wanted: &f32, _, cx| {
            let wanted = *wanted;
            this.settings
                .update(cx, |settings, cx| settings.set_custom_radius(Some(wanted), cx));
            let overrides = this.settings.read(cx).theme_overrides();
            Theme::set(Look { ..look }, &overrides, cx);
            cx.notify();
        }));

        Row::new(t!("settings-radius"), stepper).into_any_element()
    }

    /// Swatches of accent colours and one that gives the accent back to the theme.
    pub(super) fn accent_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = *cx.theme();
        let look = self.look(cx);
        let chosen = self.settings.read(cx).accent().map(str::to_owned);

        let swatch = |id: &'static str, label: SharedString, fill: Hsla, on: bool| {
            div()
                .id(id)
                .role(Role::RadioButton)
                .aria_label(label)
                .size(SWATCH)
                .flex_none()
                .rounded_full()
                .bg(fill)
                .border_2()
                .border_color(match on {
                    true => theme.foreground,
                    false => theme.border,
                })
                .cursor_pointer()
        };

        let reset = swatch(
            "accent-theme",
            t!("settings-accent-theme"),
            theme.secondary,
            chosen.is_none(),
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.settings
                .update(cx, |settings, cx| settings.set_accent(None, cx));
            let overrides = this.settings.read(cx).theme_overrides();
            Theme::set(Look { ..look }, &overrides, cx);
            cx.notify();
        }));

        let swatches = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(reset)
            .children(ACCENTS.into_iter().map(|hex| {
                let value = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
                swatch(
                    hex,
                    hex.into(),
                    rgb(value).into(),
                    chosen.as_deref() == Some(hex),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings
                        .update(cx, |settings, cx| settings.set_accent(Some(hex), cx));
                    let overrides = this.settings.read(cx).theme_overrides();
                    Theme::set(Look { ..look }, &overrides, cx);
                    cx.notify();
                }))
            }));

        Row::new(t!("settings-accent"), swatches).into_any_element()
    }
}
