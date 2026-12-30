//! The look back on a year or a month, told slide by slide over the whole window: the time
//! listened, the top artists, songs and albums, the hours and days, and a picture to keep. It
//! moves on by itself, and the arrows, the wheel, a click and the parts along the top lead
//! through it by hand.

mod charts;
mod flights;
pub(crate) mod offer;
mod sheet;
mod slides;

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::accesskit::Role;
use gpui::prelude::*;
use gpui::{
    AnyElement, App, Context, Entity, Hsla, ImageSource, MouseButton, Pixels, Render, ScrollEvent,
    Task, Window, div, img, px, relative,
};
use i18n::t;
use input::{RECAP_CONTEXT, ToggleFullscreen};
use logic::recap::{Depth, Period, Recap};
use state::{Kasana, RecapCard, RecapState, Recaps, period_name};
use ui::{
    Activate, ActiveTheme as _, Button, Dismiss, MenuItem, ModalFocus, Picker, Popovers,
    SelectFirst, SelectLast, SelectLeft, SelectRight, Spinner, Springs, Sprung, Vacancy, mix,
};

use self::flights::Flights;
use self::sheet::{Frame, Sheet};
use self::slides::{Slide, Story, accent};
use crate::shared::local::save_picture;
use crate::shared::overlay::Overlay;

/// The longest step the clocks take at once, in seconds, so a stalled frame skips no motion.
const LONGEST: f32 = 0.1;
/// How long a slide waits for the one before it to clear, and how long that takes, in seconds.
const LEAD: f32 = 0.14;
const PARTING: f32 = 0.2;
/// How long after it came a slide has nothing left to move, in seconds.
const SETTLED: f32 = 4.;
/// A clock far past every entrance, for motion that is reduced.
const STILL: f32 = 1000.;
/// How fast the accent of one slide turns into that of the next.
const TURN: f32 = 5.;
/// How far two accents may be apart and count as one.
const ALIKE: f32 = 0.004;
/// How often the part of the slide on screen fills up once nothing else moves.
const PROGRESS: Duration = Duration::from_millis(33);
/// A press longer than this only holds the slide, the way stories on a phone do.
const HOLD: Duration = Duration::from_millis(300);
/// How long the wheel rests after turning a slide, so one flick does not run through them all.
const WHEEL_REST: Duration = Duration::from_millis(450);
/// The share of the window where a click leads back.
const BACK: f32 = 0.3;
/// The strip along the top with the parts and the controls.
const HEADER: Pixels = px(sheet::HEADER);
const PART: Pixels = px(3.);
const PART_AREA: Pixels = px(15.);
/// How tall the list of periods grows before it scrolls.
const PERIODS: Pixels = px(320.);
/// The sides of the picture at the end, as one over the other.
const CARD: f32 = 1350. / 1080.;
/// How close the fade of the whole view comes to its end before it counts as done.
const FADE_REST: f32 = 1e-3;

/// A slide on its way out: which, how far its clock was, and how long it has been leaving.
struct Parting {
    slide: Slide,
    time: f32,
    gone: f32,
}

pub(crate) struct RecapView {
    recaps: Entity<Recaps>,
    story: Option<Story>,
    index: usize,
    /// How long the slide has been on, which its entrances follow, in seconds.
    time: f32,
    /// How far it has come to giving way, in seconds. It stands still while paused.
    ran: f32,
    paused: bool,
    /// Since when the pointer holds the slide down.
    hold: Option<Instant>,
    beat: Option<Instant>,
    flights: Flights,
    /// Whether the covers were sent to the places of the slide on screen.
    sent: bool,
    accent: Option<Hsla>,
    parting: Option<Parting>,
    /// How much of the view has faded in.
    shown: Sprung,
    periods: Popovers,
    focus: ModalFocus,
    wheel: Option<Instant>,
    tick: Option<Task<()>>,
}

impl RecapView {
    pub(crate) fn new(cx: &mut Context<Self>) -> Self {
        let recaps = Kasana::global(cx).recaps.clone();
        cx.observe(&recaps, |this, recaps, cx| {
            this.follow(&recaps, cx);
            cx.notify();
        })
        .detach();
        let portraits = Kasana::global(cx).portraits.clone();
        cx.observe(&portraits, |_, _, cx| cx.notify()).detach();
        // A shortcut that opens a page leads out of the recap to it.
        cx.subscribe(
            &router::trail(cx),
            |this, _, _: &router::NavigationEvent, cx| this.close(cx),
        )
        .detach();
        Self {
            recaps,
            story: None,
            index: 0,
            time: 0.,
            ran: 0.,
            paused: false,
            hold: None,
            beat: None,
            flights: Flights::default(),
            sent: false,
            accent: None,
            parting: None,
            shown: Sprung::at(0.),
            periods: Popovers::default(),
            focus: ModalFocus::new(cx),
            wheel: None,
            tick: None,
        }
    }

    /// Whether the view hides everything under it, so nothing there needs drawing.
    pub(crate) fn covers(&self, cx: &App) -> bool {
        self.recaps.read(cx).is_open() && self.shown.position() >= 1.
    }

    /// Whether any of the view shows, which has the title bar step back.
    pub(crate) fn shows(&self, cx: &App) -> bool {
        self.recaps.read(cx).is_open()
    }

    /// Starts a new story once another recap was worked out.
    fn follow(&mut self, recaps: &Entity<Recaps>, cx: &mut Context<Self>) {
        let recaps = recaps.read(cx);
        let RecapState::Ready(recap) = recaps.state() else {
            return;
        };
        let same = |story: &Story| Arc::ptr_eq(&story.recap, recap);
        if !recaps.is_open() || self.story.as_ref().is_some_and(same) {
            return;
        }
        let recap = recap.clone();
        let story = Story::new(recap.clone(), |provider, cover| {
            recaps.large_cover(provider, cover, cx)
        });
        self.want_portrait(&recap, cx);
        self.story = Some(story);
        self.index = 0;
        self.time = 0.;
        self.ran = 0.;
        self.sent = false;
        self.parting = None;
        self.accent = None;
        self.paused = cx.reduce_motion();
    }

    /// Asks for the picture of the leading artist, which only the provider in use can name.
    fn want_portrait(&self, recap: &Recap, cx: &mut Context<Self>) {
        let Some(artist) = recap.artists.first() else {
            return;
        };
        let slugs = Kasana::global(cx).session.read(cx).active_slugs();
        let reached = slugs.iter().any(|slug| **slug == *artist.provider);
        if let Some(id) = artist.id.as_ref().filter(|_| reached) {
            Kasana::global(cx)
                .portraits
                .clone()
                .update(cx, |portraits, cx| portraits.want(id, cx));
        }
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.periods.close();
        self.recaps.update(cx, |recaps, cx| {
            if recaps.is_open() {
                recaps.close(cx);
            }
        });
        cx.notify();
    }

    fn last(&self) -> usize {
        self.story
            .as_ref()
            .map_or(0, |story| story.slides.len().saturating_sub(1))
    }

    fn slide(&self) -> Option<Slide> {
        self.story.as_ref()?.slides.get(self.index).copied()
    }

    fn go(&mut self, to: usize, cx: &mut Context<Self>) {
        let to = to.min(self.last());
        let Some(slide) = self.slide().filter(|_| to != self.index) else {
            return;
        };
        self.parting = Some(Parting {
            slide,
            time: self.time,
            gone: 0.,
        });
        self.index = to;
        self.time = -LEAD;
        self.ran = 0.;
        self.sent = false;
        cx.notify();
    }

    fn next(&mut self, cx: &mut Context<Self>) {
        self.go(self.index + 1, cx);
    }

    /// Goes back a slide, or starts the first one over.
    fn previous(&mut self, cx: &mut Context<Self>) {
        match self.index {
            0 => {
                self.ran = 0.;
                cx.notify();
            }
            index => self.go(index - 1, cx),
        }
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        self.paused = !self.paused;
        cx.notify();
    }

    fn turn(&mut self, event: &ScrollEvent, window: &Window, cx: &mut Context<Self>) {
        let travel = event.delta.pixel_delta(window.line_height(), window.viewport_size()).y;
        let resting = self.wheel.is_none_or(|at| at.elapsed() > WHEEL_REST);
        if travel == Pixels::ZERO || !resting {
            return;
        }
        self.wheel = Some(Instant::now());
        match travel > Pixels::ZERO {
            true => self.previous(cx),
            false => self.next(cx),
        }
    }

    /// Whether the clock that leads to the next slide runs.
    fn running(&self) -> bool {
        !self.paused && self.hold.is_none() && !self.periods.any() && self.index < self.last()
    }

    /// Moves every clock on to now, turns the slide once its time is up, and answers how long
    /// it was since the last frame.
    fn advance(&mut self, still: bool, cx: &mut Context<Self>) -> f32 {
        let now = Instant::now();
        let step = self
            .beat
            .replace(now)
            .map_or(0., |beat| (now - beat).as_secs_f32())
            .min(LONGEST);
        self.time = match still {
            true => STILL,
            false => self.time + step,
        };
        if let Some(parting) = &mut self.parting {
            parting.gone += step;
            if still || parting.gone >= PARTING {
                self.parting = None;
            }
        }
        if self.running() {
            self.ran += step;
            if self.slide().is_some_and(|slide| self.ran >= slide.seconds()) {
                self.next(cx);
            }
        }
        step
    }

    /// Turns the accent towards that of the slide and answers whether it still turns.
    fn tint(&mut self, step: f32, still: bool, cx: &App) -> (Hsla, bool) {
        let theme = *cx.theme();
        let lead = self.story.as_ref().zip(self.slide());
        let wanted = accent(lead.and_then(|(story, slide)| story.lead(slide)), &theme, cx);
        let held = match self.accent {
            Some(held) if !still => mix(held, wanted, 1. - (-step * TURN).exp()),
            _ => wanted,
        };
        let turning = !alike(held, wanted);
        let held = match turning {
            true => held,
            false => wanted,
        };
        self.accent = Some(held);
        (held, turning)
    }

    /// The slides of the story with their covers, on a stage of `width` by `height`.
    fn stage(&mut self, width: f32, height: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let still = cx.reduce_motion();
        let step = self.advance(still, cx);
        let (accent, turning) = self.tint(step, still, cx);
        let Some(slide) = self.slide() else {
            return div().into_any_element();
        };
        let Some(story) = &mut self.story else {
            return div().into_any_element();
        };
        let artist = story.recap.artists.first().and_then(|artist| artist.id.as_ref());
        story.portrait = artist.and_then(|id| {
            let portraits = Kasana::global(cx).portraits.read(cx);
            Some(portraits.get(id)??.to_owned().into())
        });
        let story = &*story;

        let sheet = Sheet::of(width, height);
        let drift = match still {
            true => 0.,
            false => self.ran,
        };
        let spots = story.spots(slide, sheet, drift);
        if !self.sent {
            self.sent = true;
            self.flights.send(&spots);
            if still {
                self.flights.land();
            }
        }
        self.flights.advance(&spots, step);
        let covers = self
            .flights
            .draw(step, |cover| story.large(cover), window, cx);

        let frame = Frame::new(sheet, self.time, accent, cx);
        let drawn = story.draw(slide, &frame, window, cx);
        let left = self.parting.as_ref().map(|parting| {
            let frame = Frame::new(sheet, parting.time, accent, cx);
            div()
                .absolute()
                .inset_0()
                .opacity(1. - parting.gone / PARTING)
                .children(story.draw(parting.slide, &frame, window, cx))
        });
        let keep = (slide == Slide::Card).then(|| self.keep(&frame, cx));

        let drifting = slide == Slide::Intro && self.running() && !still;
        let moving = self.time < SETTLED || self.flights.moving() || turning || drifting;
        match moving && !still {
            true => {
                self.tick = None;
                window.request_animation_frame();
            }
            false if self.running() => {
                self.tick = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(PROGRESS).await;
                    this.update(cx, |_, cx| cx.notify()).ok();
                }));
            }
            false => {
                self.tick = None;
                self.beat = None;
            }
        }

        let held = cx.listener(|this, _, _, cx| {
            this.hold = Some(Instant::now());
            cx.notify();
        });
        let area = |id: &'static str, forward: bool, cx: &mut Context<Self>| {
            div()
                .id(id)
                .absolute()
                .top_0()
                .bottom_0()
                .on_click(cx.listener(move |this, _, _, cx| {
                    let long = this.hold.take().is_some_and(|at| at.elapsed() > HOLD);
                    match (long, forward) {
                        (true, _) => cx.notify(),
                        (false, true) => this.next(cx),
                        (false, false) => this.previous(cx),
                    }
                }))
        };
        let back = area("recap-back", false, cx).left_0().w(relative(BACK));
        let forward = area("recap-forward", true, cx)
            .right_0()
            .w(relative(1. - BACK));
        div()
            .id("recap-stage")
            .absolute()
            .inset_0()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, held)
            .capture_any_mouse_up(cx.listener(|_, _, _, cx| cx.notify()))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.hold = None;
                    cx.notify();
                }),
            )
            .children(covers)
            .children(left)
            .children(drawn)
            .child(back)
            .child(forward)
            .children(keep)
            .into_any_element()
    }

    /// The picture at the end with what can be done about it.
    fn keep(&self, frame: &Frame, cx: &mut Context<Self>) -> AnyElement {
        let theme = frame.theme;
        let sheet = frame.sheet;
        let (ready, songs, period) = {
            let recaps = self.recaps.read(cx);
            let period = match recaps.state() {
                RecapState::Ready(recap) => Some(recap.period),
                _ => None,
            };
            (recaps.card().clone(), recaps.playable(cx), period)
        };
        let (x, y, width) = sheet.pick((206., 84., 492.), (74., 84., 332.));
        let picture = match &ready {
            RecapCard::Ready(image) => img(ImageSource::Image(image.clone()))
                .size_full()
                .rounded(theme.radius)
                .into_any_element(),
            RecapCard::Drawing => Spinner::new("recap-drawing").into_any_element(),
            RecapCard::Failed => t!("recap-failed").into_any_element(),
        };
        let name = period.map(period_name).unwrap_or_default();
        let picture = frame
            .at(x, y, width, 0.1)
            .h(sheet.px(width * CARD))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme.radius)
            .bg(theme.foreground.opacity(0.04))
            .text_color(theme.muted_foreground)
            .child(
                div()
                    .id("recap-picture")
                    .role(Role::Image)
                    .aria_label(t!("recap-title", period = name.clone()))
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(picture),
            );

        let drawn = matches!(ready, RecapCard::Ready(_));
        let button = |id: &'static str, icon: &'static str, label| {
            Button::new(id).icon(icon).label(label).outline()
        };
        let save = Button::new("recap-save")
            .primary()
            .icon("icons/download.svg")
            .label(t!("common-save"))
            .disabled(!drawn)
            .on_click(cx.listener(|this, _, _, cx| {
                let recaps = this.recaps.clone();
                let name = recaps.read(cx).card_name();
                save_picture(
                    &name,
                    "recap",
                    move |path, cx| recaps.update(cx, |recaps, cx| recaps.save_card(path, cx)),
                    cx,
                );
            }));
        let copy = button("recap-copy", "icons/copy.svg", t!("common-copy"))
            .disabled(!drawn)
            .on_click(cx.listener(|this, _, _, cx| {
                this.recaps.update(cx, |recaps, cx| recaps.copy_card(cx));
            }));
        let play = button("recap-play", "icons/play.svg", t!("recap-play-top"))
            .disabled(songs == 0)
            .on_click(cx.listener(|this, _, _, cx| {
                this.recaps.update(cx, |recaps, cx| recaps.play(cx));
            }));
        let playlist = button(
            "recap-playlist",
            "icons/list-plus.svg",
            t!("recap-make-playlist"),
        )
        .disabled(songs == 0)
        .on_click(cx.listener(|this, _, _, cx| {
            this.recaps.update(cx, |recaps, cx| recaps.save_playlist(cx));
        }));

        let (x, y, width) = sheet.pick((760., 250., 440.), (24., 522., 432.));
        let title = frame
            .strong(sheet.pick(46., 28.));
        let actions = frame
            .at(x, y, width, 0.3)
            .flex()
            .flex_col()
            .gap_4()
            .when(sheet.tall, |this| this.items_center().text_center())
            .child(
                div()
                    .w_full()
                    .text_size(sheet.px(title.size))
                    .line_height(sheet.px(title.size * title.leading))
                    .font_weight(title.weight)
                    .child(t!("recap-title", period = name)),
            )
            .child(div().flex().flex_wrap().gap_2().child(save).child(copy))
            .child(div().flex().flex_wrap().gap_2().when(sheet.tall, |this| this.justify_center()).child(play).child(playlist));
        div()
            .absolute()
            .inset_0()
            .child(picture)
            .child(actions)
            .into_any_element()
    }

    /// The parts of the story along the top, with the period and the controls under them.
    fn header(&self, told: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let count = self.last() + 1;
        let done = match self.slide() {
            _ if self.index == self.last() => 1.,
            Some(slide) => (self.ran / slide.seconds()).clamp(0., 1.),
            None => 0.,
        };
        let parts = (0..count).filter(|_| told).map(|index| {
            let share = match index.cmp(&self.index) {
                std::cmp::Ordering::Less => 1.,
                std::cmp::Ordering::Equal => done,
                std::cmp::Ordering::Greater => 0.,
            };
            let track = div()
                .w_full()
                .h(PART)
                .rounded(PART / 2.)
                .overflow_hidden()
                .bg(theme.foreground.opacity(0.18))
                .child(
                    div()
                        .h_full()
                        .w(relative(share))
                        .rounded(PART / 2.)
                        .bg(theme.foreground),
                );
            div()
                .id(("recap-part", index))
                .role(Role::Button)
                .aria_label(t!("recap-slide", index = index + 1, count = count))
                .flex_1()
                .h(PART_AREA)
                .flex()
                .items_center()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| match index == this.index {
                    true => {
                        this.ran = 0.;
                        cx.notify();
                    }
                    false => this.go(index, cx),
                }))
                .child(track)
        });
        let parts: Vec<_> = parts.collect();

        let recaps = self.recaps.read(cx);
        let held = recaps.periods().to_vec();
        let current = match recaps.state() {
            RecapState::Ready(recap) => Some(recap.period),
            _ => None,
        };
        let picker = current.filter(|_| held.len() > 1).map(|current| {
            Picker::new("recap-period", &self.periods, period_name(current))
                .name(t!("recap-period"))
                .ghost()
                .left()
                .items(held.into_iter().enumerate().map(|(index, period)| {
                    MenuItem::new(("recap-period-item", index), period_name(period))
                        .checked(period == current)
                        .on_click(cx.listener(move |this, _, _, cx| this.open(period, cx)))
                }))
                .scroll_after(PERIODS)
        });
        let button = |id: &'static str, icon: &'static str, tooltip: &'static str| {
            Button::new(id).icon(icon).small().ghost().tooltip(tooltip)
        };
        let controls = told.then(|| {
            let (icon, hint) = match self.paused {
                true => ("icons/play.svg", "recap-resume"),
                false => ("icons/pause.svg", "recap-pause"),
            };
            [
                button("recap-previous", "icons/chevron-left.svg", "common-previous")
                    .disabled(self.index == 0)
                    .on_click(cx.listener(|this, _, _, cx| this.previous(cx))),
                button("recap-pause", icon, hint)
                    .disabled(self.index == self.last())
                    .on_click(cx.listener(|this, _, _, cx| this.toggle(cx))),
                button("recap-next", "icons/chevron-right.svg", "common-next")
                    .disabled(self.index == self.last())
                    .on_click(cx.listener(|this, _, _, cx| this.next(cx))),
            ]
        });
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(HEADER)
            .px(theme.metrics.pad)
            .flex()
            .flex_col()
            .occlude()
            .bg(solid(theme.background))
            .child(
                div()
                    .h(PART_AREA)
                    .flex_none()
                    .flex()
                    .gap_1()
                    .children(parts),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(div().flex().children(picker))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .children(controls.into_iter().flatten())
                            .child(
                                button("recap-close", "icons/x.svg", "recap-close")
                                    .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
                            ),
                    ),
            )
    }

    fn open(&mut self, period: Period, cx: &mut Context<Self>) {
        self.periods.close();
        self.recaps
            .update(cx, |recaps, cx| recaps.show(Some(period), cx));
    }
}

impl Overlay for RecapView {
    fn open(&self, _: &Window, cx: &App) -> bool {
        self.recaps.read(cx).is_open() || self.shown.position() > 0.
    }
}

impl Render for RecapView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.recaps.read(cx).is_open();
        let target = match open {
            true => 1.,
            false => 0.,
        };
        let shown = self
            .shown
            .follow(target, Springs::shell(), FADE_REST, window, cx);
        match open {
            true => self.focus.enter(window, cx),
            false => {
                self.focus.leave(window, cx);
            }
        }
        if !open && shown <= 0. {
            self.story = None;
            self.flights = Flights::default();
            self.beat = None;
            self.tick = None;
            return div().into_any_element();
        }

        let theme = *cx.theme();
        let viewport = window.viewport_size();
        let height = viewport.height - ui::snapped(theme.metrics.title_bar, window);
        let depth = self.story.as_ref().map(|story| story.recap.depth());
        let failed = matches!(self.recaps.read(cx).state(), RecapState::Failed);
        let told = !failed && depth.is_some_and(|depth| depth != Depth::Empty);
        let vacancy = |label, detail: Option<_>| {
            let vacancy = Vacancy::new(label)
                .icon("icons/disc-3.svg")
                .spoken("recap-vacancy");
            match detail {
                Some(detail) => vacancy.detail(detail),
                None => vacancy,
            }
        };
        let body = match (failed, depth) {
            (true, _) => vacancy(t!("recap-failed"), None).size_full().into_any_element(),
            (_, None) => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(Spinner::new("recap-loading"))
                .into_any_element(),
            (_, Some(Depth::Empty)) => {
                vacancy(t!("recap-empty-title"), Some(t!("recap-empty-text")))
                    .size_full()
                    .into_any_element()
            }
            _ => self.stage(viewport.width.into(), height.into(), window, cx),
        };
        let mut said: Vec<String> = Vec::new();
        if let Some(story) = self.story.as_ref().filter(|_| told) {
            let period = period_name(story.recap.period);
            said.push(t!("recap-title", period = period).to_string());
            said.extend(self.slide().map(|slide| story.spoken(slide).to_string()));
        }
        let header = self.header(told, cx);
        let said = match said.is_empty() {
            true => t!("recap-open").to_string(),
            false => said.join(". "),
        };

        div()
            .id("recap")
            .role(Role::Dialog)
            .aria_label(said)
            .absolute()
            .inset_0()
            .occlude()
            .key_context(RECAP_CONTEXT)
            .track_focus(self.focus.handle())
            .opacity(shown)
            .bg(solid(theme.background))
            .text_color(theme.foreground)
            .on_action(cx.listener(|this, _: &Dismiss, _, cx| this.close(cx)))
            .on_action(cx.listener(|this, _: &SelectLeft, _, cx| this.previous(cx)))
            .on_action(cx.listener(|this, _: &SelectRight, _, cx| this.next(cx)))
            .on_action(cx.listener(|this, _: &SelectFirst, _, cx| this.go(0, cx)))
            .on_action(cx.listener(|this, _: &SelectLast, _, cx| this.go(this.last(), cx)))
            .on_action(cx.listener(|this, _: &Activate, window, cx| {
                match this.focus.handle().is_focused(window) {
                    true => this.toggle(cx),
                    // the key belongs to the button that has the focus
                    false => cx.propagate(),
                }
            }))
            .on_action(|_: &ToggleFullscreen, _, _| {})
            .on_scroll(cx.listener(|this, event, window, cx| this.turn(event, window, cx)))
            .child(body)
            .child(header)
            .into_any_element()
    }
}

/// The page colour without the window's own transparency, since nothing shows through a recap.
pub(crate) fn solid(color: Hsla) -> Hsla {
    Hsla { a: 1., ..color }
}

fn alike(one: Hsla, other: Hsla) -> bool {
    let (one, other) = (gpui::Rgba::from(one), gpui::Rgba::from(other));
    [one.r - other.r, one.g - other.g, one.b - other.b]
        .into_iter()
        .all(|apart| apart.abs() < ALIKE)
}
