use std::cell::Cell;
use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::prelude::*;
use gpui::{
    App, Context, DragMoveEvent, Empty, Entity, Pixels, Point, SharedString, Size, Window,
    anchored, deferred, div, point, px, size,
};
use i18n::t;
use state::{AppSettings, Kasana, Lyrics, Playback, PlaybackState, TrackCard};
use ui::{ActiveTheme as _, Artwork, Button, Text, Visualizer, VisualizerStyle};

use crate::shared::visualizer::VisualizerDrive;

/// The smallest the card can be dragged to.
const LEAST: Size<Pixels> = size(px(220.), px(130.));
/// How far the card first stands from the window's right and bottom edges.
const MARGIN: Pixels = px(24.);
const FOOT: Pixels = px(120.);
/// The square that resizes the card from its corner.
const GRIP: Pixels = px(16.);
const COVER: Pixels = px(44.);

/// What a drag of the card changes, and where the card and the pointer were as it began.
#[derive(Clone)]
struct Grab {
    resize: bool,
    /// Written once the drag starts, which is after the payload was made.
    pointer: Rc<Cell<Point<Pixels>>>,
    card: TrackCard,
}

/// The playing track on a card of its own over the workspace, with the visualizer or the lyrics.
/// A double click unlocks it, and it then drags and resizes until the next double click.
pub(crate) struct FloatingCard {
    playback: Entity<Playback>,
    lyrics: Entity<Lyrics>,
    settings: Entity<AppSettings>,
    drive: VisualizerDrive,
    unlocked: bool,
}

impl FloatingCard {
    pub fn new(playback: Entity<Playback>, cx: &mut Context<Self>) -> Self {
        let kasana = Kasana::global(cx);
        let settings = kasana.settings.clone();
        let lyrics = kasana.lyrics.clone();
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        cx.observe(&lyrics, |_, _, cx| cx.notify()).detach();
        cx.observe(&playback, |_, _, cx| cx.notify()).detach();
        Self {
            playback,
            lyrics,
            settings,
            drive: VisualizerDrive::default(),
            unlocked: false,
        }
    }

    fn keep(&self, card: TrackCard, cx: &mut Context<Self>) {
        self.settings
            .update(cx, |settings, cx| settings.set_track_card(card, cx));
    }

    fn drag(&mut self, event: &DragMoveEvent<Grab>, window: &mut Window, cx: &mut Context<Self>) {
        let grab = event.drag(cx).clone();
        let moved = event.event.position - grab.pointer.get();
        let view = window.viewport_size();
        let mut card = grab.card;
        match grab.resize {
            true => {
                card.width = (px(card.width) + moved.x).clamp(LEAST.width, view.width) / px(1.);
                card.height = (px(card.height) + moved.y).clamp(LEAST.height, view.height) / px(1.);
            }
            false => {
                let right = (view.width - px(card.width)).max(Pixels::ZERO);
                let bottom = (view.height - px(card.height)).max(Pixels::ZERO);
                card.x = (px(card.x) + moved.x).clamp(Pixels::ZERO, right) / px(1.);
                card.y = (px(card.y) + moved.y).clamp(Pixels::ZERO, bottom) / px(1.);
            }
        }
        self.keep(card, cx);
    }

    /// The lines around the one being sung, or why there are none.
    fn verses(&self, cx: &App) -> gpui::Div {
        let theme = cx.theme();
        let column = div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_1()
            .overflow_hidden()
            .text_center();
        let lines = match self.lyrics.read(cx).current().map(|hit| &hit.lyrics) {
            Some(music::Lyrics::Synced { lines }) => lines,
            _ => {
                return column
                    .text_color(theme.muted_foreground)
                    .child(t!("track-card-no-lyrics"));
            }
        };
        let position = self.playback.read(cx).shown_time(cx).0;
        let active = lyrics::active(lines, position);
        let first = active.map_or(0, |at| at.saturating_sub(1));
        column.children(
            lines
                .iter()
                .enumerate()
                .skip(first)
                .take(3)
                .map(|(at, line)| {
                    let text = SharedString::from(line.text.clone());
                    match active == Some(at) {
                        true => div().text_size(theme.text(Text::Title)).child(text),
                        false => div()
                            .text_size(theme.text(Text::Small))
                            .text_color(theme.muted_foreground)
                            .child(text),
                    }
                }),
        )
    }
}

impl Render for FloatingCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut card = self.settings.read(cx).track_card();
        let track = self.playback.read(cx).shown_track(cx);
        let spectrum = (card.shown && !card.lyrics && track.is_some())
            .then(|| self.playback.read(cx).spectrum(cx))
            .flatten();
        match spectrum {
            Some(spectrum) => {
                let playing = matches!(
                    self.playback.read(cx).state(),
                    PlaybackState::Playing | PlaybackState::Loading
                );
                self.drive.show(cx.entity_id(), spectrum, playing, window);
            }
            None => self.drive.hide(cx.entity_id(), window),
        }
        let Some(track) = track.filter(|_| card.shown) else {
            return Empty.into_any_element();
        };

        let view = window.viewport_size();
        if card.x < 0. || card.y < 0. {
            card.x = (view.width - px(card.width) - MARGIN).max(Pixels::ZERO) / px(1.);
            card.y = (view.height - px(card.height) - FOOT).max(Pixels::ZERO) / px(1.);
        }
        let theme = *cx.theme();
        let unlocked = self.unlocked;
        let grab = move |resize: bool| Grab {
            resize,
            pointer: Rc::default(),
            card,
        };

        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .child(Artwork::new(track.cover.clone()).size(COVER).flex_none())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .child(SharedString::from(track.name.clone())),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(theme.text(Text::Small))
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(track.artists.clone())),
                    ),
            )
            .when(unlocked, |this| {
                this.child(
                    Button::new("card-content")
                        .ghost()
                        .small()
                        .icon(icons::path(match card.lyrics {
                            true => "icons/audio-lines.svg",
                            false => "icons/mic-vocal.svg",
                        }))
                        .tooltip(match card.lyrics {
                            true => "track-card-visualizer",
                            false => "track-card-lyrics",
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let lyrics = !card.lyrics;
                            this.keep(TrackCard { lyrics, ..card }, cx);
                        })),
                )
                .when(!card.lyrics, |this| {
                    this.child(
                        Button::new("card-style")
                            .ghost()
                            .small()
                            .icon(icons::path("icons/refresh-cw.svg"))
                            .tooltip("track-card-style")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let style = after(card.style);
                                this.keep(TrackCard { style, ..card }, cx);
                            })),
                    )
                })
                .child(
                    Button::new("card-close")
                        .ghost()
                        .small()
                        .icon(icons::path("icons/x.svg"))
                        .tooltip("track-card-close")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.unlocked = false;
                            this.keep(
                                TrackCard {
                                    shown: false,
                                    ..card
                                },
                                cx,
                            );
                        })),
                )
            });

        let body = div().flex_1().min_h_0().relative().map(|this| {
            if card.lyrics {
                return this.child(self.verses(cx));
            }
            // What the header and the padding leave of the card's height.
            let max = (px(card.height) - COVER - theme.metrics.pad * 3.).max(Pixels::ZERO);
            this.child(
                Visualizer::new(self.drive.levels(), max)
                    .style_kind(card.style)
                    .opacity(self.drive.presence())
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0(),
            )
        });

        let frame = div()
            .id("track-card")
            .role(Role::Group)
            .aria_label(t!("track-card"))
            .occlude()
            .relative()
            .w(px(card.width))
            .h(px(card.height))
            .flex()
            .flex_col()
            .gap(theme.metrics.pad)
            .p(theme.metrics.pad)
            .rounded(theme.radius)
            .bg(theme.popover)
            .text_color(theme.popover_foreground)
            .border_1()
            .border_color(match unlocked {
                true => theme.primary,
                false => theme.border,
            })
            .shadow_lg()
            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                if event.click_count() == 2 {
                    this.unlocked = !this.unlocked;
                    cx.notify();
                }
            }))
            .when(unlocked, |this| {
                this.cursor_move()
                    .on_drag(grab(false), |grab, _, window, cx| {
                        grab.pointer.set(window.mouse_position());
                        cx.new(|_| Empty)
                    })
            })
            .on_drag_move(cx.listener(Self::drag))
            .child(header)
            .child(body)
            .when(unlocked, |this| {
                this.child(
                    div()
                        .id("track-card-grip")
                        .absolute()
                        .right_0()
                        .bottom_0()
                        .size(GRIP)
                        .border_r_2()
                        .border_b_2()
                        .border_color(theme.primary)
                        .rounded_br(theme.radius)
                        .cursor_nwse_resize()
                        .on_drag(grab(true), |grab, _, window, cx| {
                            grab.pointer.set(window.mouse_position());
                            cx.new(|_| Empty)
                        }),
                )
            });

        deferred(
            anchored()
                .position(point(px(card.x), px(card.y)))
                .snap_to_window()
                .child(frame),
        )
        .into_any_element()
    }
}

/// The style after `style` among those that draw something.
fn after(style: VisualizerStyle) -> VisualizerStyle {
    let shown: Vec<_> = VisualizerStyle::ALL
        .into_iter()
        .filter(|style| style.shown())
        .collect();
    let at = shown.iter().position(|one| *one == style);
    shown[at.map_or(0, |at| (at + 1) % shown.len())]
}
