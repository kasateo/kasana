//! The card on Home that offers to look back on the year while it ends.

use gpui::accesskit::Role;
use gpui::prelude::*;
use gpui::{AnyElement, App, Corners, FontWeight, Pixels, SharedString, div, px};
use i18n::t;
use logic::recap::Period;
use state::Kasana;
use ui::{ActiveTheme as _, Artwork, Button, Text};

/// The side of a cover as a share of a card's cover on Home.
const COVER: f32 = 0.55;
/// The room the title and the buttons keep beside the covers, in covers of the card.
const WORDS: f32 = 6.8;
/// How large the title is set over the page's titles.
const TITLE: f32 = 1.15;

/// The offer in a row `width` wide, while there is a year to look back on that was not put away.
pub(crate) fn card(width: Pixels, cx: &App) -> Option<AnyElement> {
    let recaps = Kasana::global(cx).recaps.clone();
    let offer = recaps.read(cx).offer()?.clone();
    let theme = *cx.theme();
    let side = theme.metrics.cover * COVER;
    let room = (width / side - WORDS).floor().max(0.) as usize;
    let title = t!("recap-offer-title", year = offer.year.to_string());
    // the first cover follows the corners of the card, inside its border
    let inner = (theme.radius - px(1.)).max(Pixels::ZERO);
    let covers = offer
        .covers
        .iter()
        .take(room)
        .enumerate()
        .map(|(place, cover)| {
            let round = match place == 0 {
                true => inner,
                false => Pixels::ZERO,
            };
            Artwork::new(Some(SharedString::from(cover.clone())))
                .size(side)
                .corner_radius(Pixels::ZERO)
                .corners(Corners {
                    top_left: round,
                    bottom_left: round,
                    ..Corners::default()
                })
        });
    let (open, dismiss) = (recaps.clone(), recaps);
    let year = offer.year;
    Some(
        div()
            .id("recap-offer")
            .role(Role::Group)
            .aria_label(title.clone())
            .w_full()
            .flex()
            .items_center()
            .overflow_hidden()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.border)
            .bg(theme.secondary)
            .child(div().flex().flex_none().children(covers))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .px(theme.metrics.pad * 1.5)
                    .py(theme.metrics.pad)
                    .line_clamp(2)
                    .text_size(theme.text(Text::Title) * TITLE)
                    .font_weight(FontWeight::BOLD)
                    .child(title),
            )
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_2()
                    .pr(theme.metrics.pad)
                    .child(
                        Button::new("recap-offer-open")
                            .primary()
                            .label(t!("recap-offer-open"))
                            .on_click(move |_, _, cx| {
                                open.update(cx, |recaps, cx| {
                                    recaps.show(Some(Period::Year(year)), cx)
                                });
                            }),
                    )
                    .child(
                        Button::new("recap-offer-dismiss")
                            .icon("icons/x.svg")
                            .ghost()
                            .tooltip("common-dismiss")
                            .on_click(move |_, _, cx| {
                                dismiss.update(cx, |recaps, cx| recaps.dismiss_offer(cx));
                            }),
                    ),
            )
            .into_any_element(),
    )
}
