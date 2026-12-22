//! The mixes made from the listening history, on Home: a cover of four for each, and the songs
//! of the one that was opened under them.

use gpui::accesskit::Role;
use gpui::prelude::*;
use gpui::{AnyElement, Context, Corners, FontWeight, Pixels, SharedString, Window, div, px};
use i18n::t;
use logic::mixes::Kind;
use music::GenreItem;
use state::{Kasana, Mix};
use ui::{ActiveTheme as _, Artwork, Button, Text};

use super::HomeView;
use crate::shared::menus::Item;
use crate::shared::picks::{Picks, Shape};
use crate::shared::shelves::PagedHead;

/// The width a mix's cover is wanted at, and how wide it grows, in covers of a card.
const WANTED: f32 = 0.95;
const WIDEST: f32 = 1.4;
const GAP: Pixels = px(16.);
/// The covers a mix's own is put together from.
const COVERS: usize = 4;
/// The group whose hover shows the play button of a mix.
const GROUP: &str = "mix";

impl HomeView {
    /// The shelf of mixes, once the history holds enough for one.
    pub(super) fn mix_shelf(
        &mut self,
        width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let mixes = Kasana::global(cx).mixes.clone();
        let all = mixes.read(cx).all().to_vec();
        if all.is_empty() {
            return None;
        }
        let theme = *cx.theme();
        let count = all.len() as f32;
        let wanted = theme.metrics.cover * WANTED;
        let across = ((width + GAP) / (wanted + GAP)).floor().max(2.).min(count);
        let side = ((width - GAP * (across - 1.)) / across).min(theme.metrics.cover * WIDEST);
        let refresh = Button::new("mixes-refresh")
            .ghost()
            .small()
            .icon("icons/refresh-cw.svg")
            .tooltip("mixes-refresh")
            .on_click(move |_, _, cx| mixes.update(cx, |mixes, cx| mixes.refresh(cx)));
        let opened = self
            .mix
            .and_then(|kind| all.iter().find(|mix| mix.kind == kind))
            .cloned();
        let cards: Vec<AnyElement> = all.iter().map(|mix| self.mix_card(mix, side, cx)).collect();
        Some(
            div()
                .flex()
                .flex_col()
                .child(
                    PagedHead::new("mixes", t!("mixes-title"))
                        .action(Some(refresh))
                        .pb_3(),
                )
                .child(div().flex().flex_wrap().gap(GAP).children(cards))
                .children(
                    opened.map(|mix| div().pt_5().child(self.mix_songs(&mix, width, window, cx))),
                )
                .into_any_element(),
        )
    }

    fn mix_card(&self, mix: &Mix, side: Pixels, cx: &mut Context<Self>) -> AnyElement {
        let theme = *cx.theme();
        let kind = mix.kind;
        let chosen = self.mix == Some(kind);
        let name = mix_name(kind);
        let covers: Vec<SharedString> = mix
            .covers(COVERS)
            .into_iter()
            .map(|cover| SharedString::from(cover.to_owned()))
            .collect();
        // fewer than four covers show the first one whole
        let (shown, edge) = match covers.len() >= COVERS {
            true => (COVERS, side / 2.),
            false => (1, side),
        };
        let round = Artwork::rounding(cx);
        let art = div()
            .relative()
            .size(side)
            .overflow_hidden()
            .rounded(round)
            .bg(theme.secondary)
            .children(
                covers
                    .into_iter()
                    .take(shown)
                    .enumerate()
                    .map(|(place, cover)| {
                        let corner = |at: usize| match shown == 1 || place == at {
                            true => round,
                            false => Pixels::ZERO,
                        };
                        Artwork::new(Some(cover))
                            .size(edge)
                            .absolute()
                            .left(edge * (place % 2) as f32)
                            .top(edge * (place / 2) as f32)
                            .corner_radius(Pixels::ZERO)
                            .corners(Corners {
                                top_left: corner(0),
                                top_right: corner(1),
                                bottom_left: corner(2),
                                bottom_right: corner(3),
                            })
                    }),
            )
            .child(
                div()
                    .absolute()
                    .right_2()
                    .bottom_2()
                    .opacity(0.)
                    .group_hover(GROUP, |this| this.opacity(1.))
                    .child(
                        Button::new(("mix-play", kind as usize))
                            .primary()
                            .icon("icons/play-filled.svg")
                            .name(t!("mixes-play", name = &name))
                            .on_click(move |_, _, cx| {
                                cx.stop_propagation();
                                let mixes = Kasana::global(cx).mixes.clone();
                                mixes.update(cx, |mixes, cx| mixes.play(kind, 0, cx));
                            }),
                    ),
            );
        div()
            .id(("mix", kind as usize))
            .group(GROUP)
            .role(Role::Button)
            .aria_label(name.clone())
            .aria_expanded(chosen)
            .w(side)
            .flex()
            .flex_col()
            .gap_2()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.mix = match this.mix == Some(kind) {
                    true => None,
                    false => Some(kind),
                };
                this.mix_page = super::Pager::default();
                this.context_menu = None;
                cx.notify();
            }))
            .child(art)
            .child(
                div()
                    .truncate()
                    .text_size(theme.text(Text::Body))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(match chosen || self.mix.is_none() {
                        true => theme.foreground,
                        false => theme.muted_foreground,
                    })
                    .child(name),
            )
            .into_any_element()
    }

    /// The songs of an opened mix, played from any of them on.
    fn mix_songs(
        &mut self,
        mix: &Mix,
        width: Pixels,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let kind = mix.kind;
        let name = mix_name(kind);
        let shape = Shape::new(width, mix.tracks.len());
        let pages = shape.pages;
        let page = self.mix_page.fit(shape.columns, shape.pages);
        let tracks = mix.tracks.clone();
        let home = cx.entity().downgrade();
        let save = Button::new("mix-save")
            .outline()
            .small()
            .icon("icons/list-plus.svg")
            .label(t!("recap-make-playlist"))
            .on_click(move |_, _, cx| {
                let mixes = Kasana::global(cx).mixes.clone();
                let name = name.to_string();
                mixes.update(cx, |mixes, cx| mixes.save(kind, name, cx));
            });
        Picks::new(
            "mix-songs",
            tracks.clone(),
            self.playback.clone(),
            width,
            page,
        )
        .title(mix_key(kind))
        .action(Some(save))
        .on_start(move |place, cx| {
            let mixes = Kasana::global(cx).mixes.clone();
            mixes.update(cx, |mixes, cx| mixes.play(kind, place, cx));
        })
        .on_previous(cx.listener(|this, _, _, cx| {
            this.mix_page.page = this.mix_page.page.saturating_sub(1);
            this.context_menu = None;
            cx.notify();
        }))
        .on_next(cx.listener(move |this, _, _, cx| {
            this.mix_page.page = (this.mix_page.page + 1).min(pages.saturating_sub(1));
            this.context_menu = None;
            cx.notify();
        }))
        .on_context_menu(move |place, event, _, cx| {
            let item = tracks.get(place).cloned().map(GenreItem::Track);
            let Some(item) = item.as_ref().and_then(Item::of) else {
                return;
            };
            let position = event.position;
            home.update(cx, |this, cx| {
                this.menus.reset(cx);
                this.context_menu = Some((item, position));
                cx.notify();
            })
            .ok();
        })
        .into_any_element()
    }
}

fn mix_key(kind: Kind) -> &'static str {
    match kind {
        Kind::OnRepeat => "mix-on-repeat",
        Kind::Forgotten => "mix-forgotten",
        Kind::DeepCuts => "mix-deep-cuts",
        Kind::Morning => "mix-morning",
        Kind::Night => "mix-night",
    }
}

fn mix_name(kind: Kind) -> SharedString {
    i18n::lookup(mix_key(kind), None)
}
