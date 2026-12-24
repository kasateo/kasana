use std::cell::Cell;
use std::rc::Rc;

use gpui::accesskit::Role;
use gpui::prelude::*;
use gpui::{
    AnyElement, App, Context, DragMoveEvent, Empty, Entity, MouseButton, MouseDownEvent, Pixels,
    Point, SharedString, Size, Stateful, StyleRefinement, Window, div, point, px, size,
};
use i18n::t;
use music::Track;
use router::{Destination, SettingsPage, navigate};
use state::{
    AppSettings, CardBackdrop, Kasana, Playback, PlaybackState, Queue, SideTab, TrackCard,
};
use ui::{ActiveTheme as _, Artwork, Button, Text, Theme, VisualizerStyle};

use crate::chrome::aside::Aside;
use crate::shared::ambient::{Ambient, Landed};
use crate::shared::visualizer::{SpectrumLook, SpectrumView, VisualizerDrive};

/// The smallest the card can be dragged to.
pub const LEAST: Size<Pixels> = size(px(240.), px(150.));
/// How far the card first stands from the window's right and bottom edges.
const MARGIN: Pixels = px(24.);
const FOOT: Pixels = px(120.);
/// The square at each corner that resizes the card, and the mark drawn in it.
const GRIP: Pixels = px(18.);
const MARK: Pixels = px(10.);
/// The cover's share of the card's height, and the smallest and largest it is drawn.
const COVER: f32 = 0.2;
const COVERS: [Pixels; 2] = [px(44.), px(112.)];
/// The size of card the lyrics show at their own size on. They shrink and grow with the card.
const LYRICS_FRAME: Size<Pixels> = size(px(470.), px(330.));
const LYRICS_SCALES: [f32; 2] = [0.6, 1.8];
/// How finely the lyrics follow the card's size, so a drag does not lay them out every pixel.
const LYRICS_STEP: f32 = 0.05;
/// The share of the card the visualizer rises to behind the lyrics, and how much it holds back.
const BEHIND: f32 = 0.42;
const BEHIND_OPACITY: f32 = 0.5;
/// How dark the shade over a cover laid behind the card is, so what stands on it reads.
const SHADE: f32 = 0.62;

/// What a drag of the card moves.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hold {
    Whole,
    /// A corner, by whether it is the right one and whether it is the bottom one.
    Corner {
        right: bool,
        bottom: bool,
    },
}

/// Moves and resizes the window a card stands in, which only the platform can do. The app hands
/// one over with the window.
pub trait Carrier {
    /// Notes where the window and the pointer are as a drag begins.
    fn grab(&self, window: &Window);
    /// Takes the window along to where the pointer is now.
    fn carry(&self, hold: Hold, window: &Window, cx: &mut App);
}

const CORNERS: [(bool, bool); 4] = [(false, false), (true, false), (false, true), (true, true)];

/// What a drag of the card changes, and where the card and the pointer were as it began.
#[derive(Clone)]
struct Grab {
    hold: Hold,
    /// Written once the drag starts, which is after the payload was made.
    pointer: Rc<Cell<Point<Pixels>>>,
    card: TrackCard,
}

/// The playing track on a card of its own over the workspace, a small fullscreen player: the
/// cover's flowing colours with the lyrics sheet or the visualizer over them. A double click
/// unlocks it, and it then drags and resizes until the next double click or a click elsewhere.
pub struct FloatingCard {
    playback: Entity<Playback>,
    settings: Entity<AppSettings>,
    ambient: Entity<Ambient>,
    lyrics: Entity<Aside>,
    drive: VisualizerDrive,
    spectrum: Entity<SpectrumView>,
    unlocked: bool,
    /// Whether the press of this double click is what unlocked the card, so its release does not
    /// lock it again.
    fresh: bool,
    hovered: bool,
    /// Where a drag has the card, saved once it ends.
    moved: Option<TrackCard>,
    /// What moves the window the card fills, `None` for the card inside the app.
    carrier: Option<Rc<dyn Carrier>>,
}

impl FloatingCard {
    /// A card that fills a window of its own, which `carrier` moves.
    pub fn alone(carrier: Rc<dyn Carrier>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let kasana = Kasana::global(cx);
        let (playback, queue) = (kasana.playback.clone(), kasana.queue.clone());
        // A press anywhere else ends the editing, as it does inside the app.
        cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() && this.unlocked {
                this.unlocked = false;
                cx.notify();
            }
        })
        .detach();
        Self {
            carrier: Some(carrier),
            ..Self::new(playback, queue, cx)
        }
    }

    pub fn new(playback: Entity<Playback>, queue: Entity<Queue>, cx: &mut Context<Self>) -> Self {
        let settings = Kasana::global(cx).settings.clone();
        cx.observe(&settings, |_, _, cx| cx.notify()).detach();
        cx.observe(&playback, |_, _, cx| cx.notify()).detach();
        let ambient = cx.new(Ambient::framed);
        // the lyrics and the spectrum wear the colours sampled off the cover
        cx.subscribe(&ambient, |_, _, _: &Landed, cx| cx.notify())
            .detach();
        let lyrics = cx.new(|cx| Aside::new(queue, playback.clone(), SideTab::Lyrics, false, cx));
        lyrics.update(cx, |lyrics, cx| lyrics.set_shown(false, cx));
        let drive = VisualizerDrive::default();
        let spectrum = cx.new(|_| SpectrumView::new(drive.clone()));
        drive.draw_through(spectrum.entity_id());
        Self {
            playback,
            settings,
            ambient,
            lyrics,
            drive,
            spectrum,
            unlocked: false,
            fresh: false,
            hovered: false,
            moved: None,
            carrier: None,
        }
    }

    fn keep(&self, card: TrackCard, cx: &mut Context<Self>) {
        self.settings
            .update(cx, |settings, cx| settings.set_track_card(card, cx));
    }

    fn drag(&mut self, event: &DragMoveEvent<Grab>, window: &mut Window, cx: &mut Context<Self>) {
        if !self.unlocked {
            return;
        }
        self.fresh = false;
        let grab = event.drag(cx).clone();
        if let Some(carrier) = self.carrier.clone() {
            carrier.carry(grab.hold, window, cx);
            return;
        }
        let by = event.event.position - grab.pointer.get();
        self.moved = Some(match grab.hold {
            Hold::Whole => shifted(grab.card, by, window.viewport_size()),
            Hold::Corner { right, bottom } => {
                resized(grab.card, by, right, bottom, window.viewport_size())
            }
        });
        cx.notify();
    }

    /// Where the card stands now. One a drag let go of is saved after the frame.
    fn card(&mut self, window: &Window, cx: &mut Context<Self>) -> TrackCard {
        let mut card = self.settings.read(cx).track_card();
        if self.carrier.is_some() {
            let view = window.viewport_size();
            (card.x, card.y) = (0., 0.);
            (card.width, card.height) = (f32::from(view.width), f32::from(view.height));
            return card;
        }
        if let Some(moved) = self.moved {
            card = TrackCard {
                x: moved.x,
                y: moved.y,
                width: moved.width,
                height: moved.height,
                ..card
            };
            if !cx.has_active_drag() {
                self.moved = None;
                cx.defer_in(window, move |this, _, cx| this.keep(card, cx));
            }
        }
        let view = window.viewport_size();
        if card.x < 0. || card.y < 0. {
            card.x = f32::from(view.width - px(card.width) - MARGIN);
            card.y = f32::from(view.height - px(card.height) - FOOT);
        }
        // a window that shrank since keeps the whole card in sight
        card.width = card.width.min(f32::from(view.width));
        card.height = card.height.min(f32::from(view.height));
        shifted(card, Point::default(), view)
    }

    fn header(&self, track: &Track, cover: Pixels, theme: &Theme) -> gpui::Div {
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(theme.metrics.pad)
            .child(
                Artwork::new(track.cover.clone())
                    .size(cover)
                    .corner_radius(theme.radius)
                    .flex_none(),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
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
    }

    /// The card's buttons, which show under the pointer and while it is unlocked.
    fn controls(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let card = self.settings.read(cx).track_card();
        let enabled = self.settings.read(cx).lyrics_enabled();
        let ink = theme.foreground;
        div()
            .id("track-card-controls")
            .absolute()
            .top(theme.metrics.pad / 2.)
            .right(theme.metrics.pad / 2.)
            .flex()
            .gap_1()
            .rounded(theme.radius)
            .bg(theme.background.opacity(0.7))
            // a press on a button neither drags nor unlocks the card under it
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when(enabled, |this| {
                this.child(
                    Button::new("card-content")
                        .ghost()
                        .small()
                        .tint(ink)
                        .icon(match card.lyrics {
                            true => "icons/audio-lines.svg",
                            false => "icons/mic-vocal.svg",
                        })
                        .tooltip(match card.lyrics {
                            true => "track-card-visualizer",
                            false => "track-card-lyrics",
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let lyrics = !card.lyrics;
                            this.keep(TrackCard { lyrics, ..card }, cx);
                        })),
                )
            })
            .child(
                Button::new("card-style")
                    .ghost()
                    .small()
                    .tint(ink)
                    .icon("icons/refresh-cw.svg")
                    .tooltip("track-card-style")
                    .on_click(cx.listener(|this, _, _, cx| {
                        let playback = this.playback.read(cx);
                        let next = after(playback.visualizer_style(cx));
                        let song = playback.shown_track(cx).and_then(|track| track.id);
                        this.settings.update(cx, |settings, cx| {
                            // a song with a visualizer of its own keeps to its own
                            match song.filter(|id| settings.song_visualizer_style(id).is_some()) {
                                Some(id) => settings.set_song_visualizer_style(id, Some(next), cx),
                                None => settings.set_visualizer_style(next, cx),
                            }
                        });
                    })),
            )
            .child(
                Button::new("card-settings")
                    .ghost()
                    .small()
                    .tint(ink)
                    .icon("icons/settings.svg")
                    .tooltip("track-card-settings")
                    .on_click(cx.listener(|this, _, _, cx| {
                        navigate(Destination::Settings(SettingsPage::NowPlaying), cx);
                        if this.carrier.is_some() {
                            cx.dispatch_action(&input::ShowMainWindow);
                        }
                    })),
            )
            .child(
                Button::new("card-on-top")
                    .ghost()
                    .small()
                    .tint(ink)
                    .selected(card.on_top)
                    .icon("icons/pin.svg")
                    .tooltip(match card.on_top {
                        true => "track-card-in-app",
                        false => "track-card-on-top",
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.unlocked = false;
                        this.hovered = false;
                        let on_top = !card.on_top;
                        this.keep(TrackCard { on_top, ..card }, cx);
                    })),
            )
            .child(
                Button::new("card-close")
                    .ghost()
                    .small()
                    .tint(ink)
                    .icon("icons/x.svg")
                    .tooltip("track-card-close")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.unlocked = false;
                        this.hovered = false;
                        let shown = false;
                        this.keep(TrackCard { shown, ..card }, cx);
                    })),
            )
            .into_any_element()
    }

    /// The playback buttons, on a strip at the foot of the card.
    fn transport(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let playback = self.playback.read(cx);
        let playing = match playback.steered(cx) {
            Some(elsewhere) => elsewhere.state.playing,
            None => matches!(
                playback.state(),
                PlaybackState::Playing | PlaybackState::Loading
            ),
        };
        let button = |id: &'static str, icon: &'static str, name: &'static str| {
            Button::new(id)
                .ghost()
                .small()
                .tint(theme.foreground)
                .icon(icon)
                .tooltip_above(name)
        };
        let press = |act: fn(&mut Playback, &mut Context<Playback>)| {
            cx.listener(move |this: &mut Self, _: &gpui::ClickEvent, _, cx| {
                this.playback.update(cx, act);
            })
        };
        let toggle = match playing {
            true => button("card-toggle", "icons/pause.svg", "play-pause"),
            false => button("card-toggle", "icons/play.svg", "common-play"),
        };
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(theme.metrics.pad / 2.)
            .flex()
            .justify_center()
            .child(
                div()
                    .id("track-card-transport")
                    .flex()
                    .gap_1()
                    .rounded(theme.radius)
                    .bg(theme.background.opacity(0.7))
                    .occlude()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        button("card-previous", "icons/skip-back.svg", "player-previous")
                            .on_click(press(Playback::previous)),
                    )
                    .child(toggle.on_click(press(Playback::toggle_play)))
                    .child(
                        button("card-next", "icons/skip-forward.svg", "player-next")
                            .on_click(press(Playback::next)),
                    ),
            )
            .into_any_element()
    }

    /// What lies behind everything on the card.
    fn backdrop(
        &self,
        card: TrackCard,
        cover: Option<std::sync::Arc<str>>,
        radius: Pixels,
        theme: &Theme,
    ) -> Option<AnyElement> {
        let place = div().absolute().inset_0().opacity(card.opacity);
        let backdrop = match card.backdrop {
            CardBackdrop::Clear => return None,
            CardBackdrop::Theme => place.rounded(radius).bg(theme.popover),
            CardBackdrop::Colors => place.child(
                self.ambient
                    .clone()
                    .cached(StyleRefinement::default().absolute().size_full())
                    .island(),
            ),
            CardBackdrop::Cover => place
                .child(
                    Artwork::new(cover)
                        .size(px(card.width))
                        .wide(px(card.height))
                        .corner_radius(radius),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(radius)
                        .bg(theme.background.opacity(SHADE)),
                ),
        };
        Some(backdrop.into_any_element())
    }

    /// What drags the card by `hold`.
    fn handle(
        &self,
        element: Stateful<gpui::Div>,
        hold: Hold,
        card: TrackCard,
    ) -> Stateful<gpui::Div> {
        let carrier = self.carrier.clone();
        let grab = Grab {
            hold,
            pointer: Rc::default(),
            card,
        };
        element.on_drag(grab, move |grab, _, window, cx| {
            if let Some(carrier) = &carrier {
                carrier.grab(window);
            }
            grab.pointer.set(window.mouse_position());
            cx.new(|_| Empty)
        })
    }
}

impl Render for FloatingCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let card = self.card(window, cx);
        let alone = self.carrier.is_some();
        if alone {
            let theme = *cx.theme();
            window.set_rem_size(theme.font_size);
            window.set_zoom(self.settings.read(cx).interface_scale(), cx);
        }
        // the card stands either in the app or in the window of its own, never in both
        let track = self
            .playback
            .read(cx)
            .shown_track(cx)
            .filter(|_| card.shown && card.on_top == alone);
        let settings = self.settings.read(cx);
        let lyrics = card.lyrics && settings.lyrics_enabled();
        let style = self.playback.read(cx).visualizer_style(cx);
        let tuning = settings.visualizer_tuning(style);
        let visible = style.shown() && (!lyrics || card.behind);
        let flowing = card.backdrop != CardBackdrop::Theme;

        let spectrum = (track.is_some() && visible)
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
        let sung = track.is_some() && lyrics;
        self.lyrics
            .update(cx, |aside, cx| aside.set_shown(sung, cx));
        let Some(track) = track else {
            return Empty.into_any_element();
        };

        let radius = cx.theme().radius;
        let theme = match flowing {
            true => {
                self.ambient.update(cx, |ambient, cx| {
                    ambient.round(radius);
                    ambient.follow(track.cover.as_deref().map(str::to_owned), cx);
                });
                self.ambient.read(cx).theme(cx)
            }
            false => *cx.theme(),
        };
        let (width, height) = (px(card.width), px(card.height));
        let pad = theme.metrics.pad;
        let cover = (height * COVER).clamp(COVERS[0], COVERS[1]).round();
        let room = match card.info {
            true => (height - cover - pad * 3.).max(Pixels::ZERO),
            false => (height - pad * 2.).max(Pixels::ZERO),
        };

        if lyrics {
            let scale = (width / LYRICS_FRAME.width)
                .min(height / LYRICS_FRAME.height)
                .clamp(LYRICS_SCALES[0], LYRICS_SCALES[1]);
            let scale = (scale * card.text / LYRICS_STEP).round() * LYRICS_STEP;
            self.lyrics
                .update(cx, |aside, cx| aside.set_inset(&theme, scale, cx));
        }
        let max = match lyrics {
            true => height * BEHIND,
            false => room,
        };
        let presence = self.drive.presence();
        let visualizer = (presence > 0.).then(|| {
            let look = SpectrumLook {
                max,
                style,
                tuning,
                tint: Some(match (flowing, theme.tint) {
                    (true, Some(tint)) => theme.primary_of(tint),
                    _ => theme.primary,
                }),
                corner: (radius > Pixels::ZERO).then_some(radius),
            };
            let changed = self
                .spectrum
                .update(cx, |spectrum, _| spectrum.set_look(look));
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom_0()
                .h(max)
                .when(lyrics, |this| this.opacity(BEHIND_OPACITY))
                .child(match changed {
                    true => self.spectrum.clone().into_any_element(),
                    false => self
                        .spectrum
                        .clone()
                        .cached(StyleRefinement::default().size_full())
                        .island()
                        .into_any_element(),
                })
        });

        let unlocked = self.unlocked;
        let grip = theme.primary;
        // Everything the card shows lies under one surface that takes the pointer, so a press on
        // a verse moves the card rather than the song.
        let surface = div()
            .id("track-card-surface")
            .absolute()
            .inset_0()
            .occlude()
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if this.hovered != *hovered {
                    this.hovered = *hovered;
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, cx| {
                    this.fresh = event.click_count == 2 && !this.unlocked;
                    if this.fresh {
                        this.unlocked = true;
                        cx.notify();
                    }
                }),
            )
            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                if event.click_count() == 2 && !std::mem::take(&mut this.fresh) {
                    this.unlocked = false;
                    cx.notify();
                }
            }))
            .when(unlocked, |this| this.cursor_move());

        div()
            .id("track-card")
            .role(Role::Group)
            .aria_label(t!("track-card"))
            .absolute()
            .left(px(card.x))
            .top(px(card.y))
            .w(width)
            .h(height)
            .rounded(radius)
            .text_color(theme.foreground)
            .when(!alone && card.backdrop != CardBackdrop::Clear, |this| {
                this.shadow_lg()
            })
            .when(unlocked, |this| {
                this.on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.unlocked = false;
                    cx.notify();
                }))
            })
            .on_drag_move(cx.listener(Self::drag))
            .children(self.backdrop(card, track.cover.clone(), radius, &theme))
            .children(visualizer)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .gap(pad)
                    .p(pad)
                    .when(card.info, |this| {
                        this.child(self.header(&track, cover, &theme))
                    })
                    .when(lyrics, |this| {
                        this.child(
                            div().flex_1().min_h_0().child(
                                self.lyrics
                                    .clone()
                                    .cached(StyleRefinement::default().size_full())
                                    .island(),
                            ),
                        )
                    }),
            )
            .child(self.handle(surface, Hold::Whole, card))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .border_1()
                    .border_color(match (unlocked, card.backdrop) {
                        (true, _) => grip,
                        (false, CardBackdrop::Clear) => gpui::transparent_black(),
                        (false, _) => theme.border.opacity(card.opacity),
                    }),
            )
            .when(unlocked, |this| {
                this.children(CORNERS.map(|(right, bottom)| {
                    let corner = div()
                        .id(SharedString::from(format!("track-card-{right}-{bottom}")))
                        .absolute()
                        .size(GRIP)
                        .occlude()
                        .map(|this| match right {
                            true => this.right_0(),
                            false => this.left_0(),
                        })
                        .map(|this| match bottom {
                            true => this.bottom_0(),
                            false => this.top_0(),
                        })
                        .map(|this| match right == bottom {
                            true => this.cursor_nwse_resize(),
                            false => this.cursor_nesw_resize(),
                        })
                        .child(mark(right, bottom, radius, grip));
                    self.handle(corner, Hold::Corner { right, bottom }, card)
                }))
            })
            .when(unlocked || self.hovered, |this| {
                this.child(self.controls(&theme, cx))
            })
            .when(card.buttons && self.hovered && !unlocked, |this| {
                this.child(self.transport(&theme, cx))
            })
            .into_any_element()
    }
}

/// The bracket drawn in a corner of an unlocked card.
fn mark(right: bool, bottom: bool, radius: Pixels, color: gpui::Hsla) -> gpui::Div {
    div()
        .absolute()
        .size(MARK + radius / 2.)
        .border_color(color)
        .map(|this| match (right, bottom) {
            (false, false) => this
                .left_0()
                .top_0()
                .border_l_2()
                .border_t_2()
                .rounded_tl(radius),
            (true, false) => this
                .right_0()
                .top_0()
                .border_r_2()
                .border_t_2()
                .rounded_tr(radius),
            (false, true) => {
                (this.left_0().bottom_0().border_l_2().border_b_2()).rounded_bl(radius)
            }
            (true, true) => {
                (this.right_0().bottom_0().border_r_2().border_b_2()).rounded_br(radius)
            }
        })
}

/// `card` moved `by`, kept whole within `view`.
fn shifted(mut card: TrackCard, by: Point<Pixels>, view: Size<Pixels>) -> TrackCard {
    let most = point(
        (f32::from(view.width) - card.width).max(0.),
        (f32::from(view.height) - card.height).max(0.),
    );
    card.x = (card.x + f32::from(by.x)).clamp(0., most.x);
    card.y = (card.y + f32::from(by.y)).clamp(0., most.y);
    card
}

/// `card` with one corner moved `by` and the opposite one held where it is.
fn resized(
    mut card: TrackCard,
    by: Point<Pixels>,
    right: bool,
    bottom: bool,
    view: Size<Pixels>,
) -> TrackCard {
    let side = |at: f32, long: f32, by: f32, far: bool, least: f32, view: f32| match far {
        true => (at, (long + by).clamp(least, (view - at).max(least))),
        false => {
            let end = at + long;
            let long = (long - by).clamp(least, end.max(least));
            (end - long, long)
        }
    };
    (card.x, card.width) = side(
        card.x,
        card.width,
        f32::from(by.x),
        right,
        f32::from(LEAST.width),
        f32::from(view.width),
    );
    (card.y, card.height) = side(
        card.y,
        card.height,
        f32::from(by.y),
        bottom,
        f32::from(LEAST.height),
        f32::from(view.height),
    );
    card
}

/// The style after `style` among those that draw something.
fn after(style: VisualizerStyle) -> VisualizerStyle {
    let shown = || VisualizerStyle::ALL.into_iter().filter(|one| one.shown());
    shown()
        .skip_while(|one| *one != style)
        .nth(1)
        .or_else(|| shown().next())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corner_holds_the_opposite_one_still() {
        let card = TrackCard {
            x: 100.,
            y: 100.,
            width: 400.,
            height: 300.,
            ..TrackCard::default()
        };
        let view = size(px(1000.), px(800.));
        let smaller = resized(card, point(px(900.), px(50.)), false, false, view);
        assert_eq!(smaller.width, f32::from(LEAST.width));
        assert_eq!(smaller.x + smaller.width, 500.);
        assert_eq!((smaller.y, smaller.height), (150., 250.));
        let wider = resized(card, point(px(900.), px(0.)), true, true, view);
        assert_eq!((wider.x, wider.width), (100., 900.));
    }
}
