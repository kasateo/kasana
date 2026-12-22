//! The window of the installer.

use std::f32::consts::TAU;
use std::path::Path;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    Animation, AnimationExt as _, App, Bounds, ClickEvent, Context, Div, FontWeight, Hsla,
    ImageSource, MouseButton, PathPromptOptions, Pixels, Render, Resource, SharedString, Stateful,
    TitlebarOptions, Window, WindowBounds, WindowControlArea, WindowOptions, div, ease_out_quint,
    img, point, px, relative, rgb, size, svg,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::assets::Assets;
use crate::engine::{self, Options, Shared};
use crate::lang::tr;

const WIDTH: Pixels = px(440.);
const HEIGHT: Pixels = px(456.);
const MARGIN: Pixels = px(32.);
const RADIUS: Pixels = px(5.);

const GROUND: u32 = 0x0e_0f_11;
const RAISED: u32 = 0x1b_1c_20;
const EDGE: u32 = 0x2a_2c_31;
const TEXT: u32 = 0xf4_f4_f5;
const QUIET: u32 = 0x9a_9c_a3;
const FAINT: u32 = 0x3a_3c_42;
const ACCENT: u32 = 0xe5_30_4c;

/// The bars of the wave under the name, which fill as the work goes on.
const BARS: usize = 47;
const WAVE: f32 = 64.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Welcome,
    Working,
    Done,
    Failed,
}

struct Setup {
    removes: bool,
    screen: Screen,
    options: Options,
    /// Whether Kasana is installed already.
    known: bool,
    purge: bool,
    shared: Shared,
    /// What the wave shows. It eases towards the real share, so it never jumps.
    shown: f32,
    /// Seconds since the window opened, for the wave to move by.
    time: f32,
    error: String,
}

impl Setup {
    fn new(args: &[String], cx: &mut Context<Self>) -> Self {
        let options = crate::options(args);
        let removes = args.iter().any(|arg| arg == "--uninstall");
        let mut setup = Self {
            removes,
            screen: Screen::Welcome,
            known: options.dir.join(engine::PROGRAM).is_file(),
            options,
            purge: false,
            shared: Shared::default(),
            shown: 0.,
            time: 0.,
            error: String::new(),
        };
        if setup.options.update {
            setup.begin(cx);
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                if this.update(cx, Self::tick).is_err() {
                    break;
                }
            }
        })
        .detach();
        setup
    }

    fn begin(&mut self, cx: &mut Context<Self>) {
        self.shared = Shared::default();
        self.screen = Screen::Working;
        self.shown = 0.;
        let shared = self.shared.clone();
        let (removes, purge) = (self.removes, self.purge);
        let mut options = self.options.clone();
        if self.known {
            // shortcuts are made once, so a deleted one stays deleted
            options.desktop = false;
        }
        std::thread::spawn(move || match removes {
            true => engine::uninstall(purge, &shared),
            false => engine::install(&options, &shared),
        });
        cx.notify();
    }

    fn tick(&mut self, cx: &mut Context<Self>) {
        self.time += 0.016;
        if self.screen == Screen::Working {
            let (share, outcome) = match self.shared.lock() {
                Ok(progress) => (progress.fraction, progress.outcome.clone()),
                Err(_) => (0., Some(Err("the work stopped".to_owned()))),
            };
            let goal = if outcome.is_some() {
                1.
            } else {
                share.min(0.98)
            };
            self.shown += (goal - self.shown) * 0.14;
            match outcome {
                Some(Err(error)) => {
                    self.error = error;
                    self.screen = Screen::Failed;
                }
                // the wave reaches its end before the screen changes
                Some(Ok(())) if self.shown > 0.995 => match self.options.update {
                    true => self.launch(cx),
                    false => self.screen = Screen::Done,
                },
                _ => {}
            }
        }
        cx.notify();
    }

    fn browse(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picked.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            // always a folder of its own, so a chosen Documents never fills with files
            let own = path
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case("Kasana"));
            let dir = if own { path } else { path.join("Kasana") };
            this.update(cx, |this, cx| {
                this.known = dir.join(engine::PROGRAM).is_file();
                this.options.dir = dir;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn launch(&mut self, cx: &mut Context<Self>) {
        let dir = &self.options.dir;
        std::process::Command::new(dir.join(engine::PROGRAM))
            .current_dir(dir)
            .spawn()
            .ok();
        cx.quit();
    }

    fn says(&self) -> SharedString {
        match (self.removes, self.screen) {
            (true, Screen::Done) => tr("Removed", "Удалена").into(),
            (true, _) => tr("Remove from this computer", "Удаление с компьютера").into(),
            (false, Screen::Done) => tr("Installed", "Установлена").into(),
            (false, _) => format!("{} {}", tr("Version", "Версия"), engine::VERSION).into(),
        }
    }

    fn bar(&self) -> impl IntoElement {
        div()
            .id("drag")
            .flex()
            .flex_none()
            .h(px(40.))
            .items_center()
            .justify_end()
            .px(px(6.))
            .gap(px(2.))
            .window_control_area(WindowControlArea::Drag)
            .child(
                control("minimize", "minus.svg", WindowControlArea::Min)
                    .on_click(|_, window, _| window.minimize_window()),
            )
            .child(
                control("close", "close.svg", WindowControlArea::Close)
                    .on_click(|_, _, cx| cx.quit()),
            )
    }

    /// The wave: still while there is nothing to do, and filling in the accent as the work goes on.
    fn wave(&self) -> impl IntoElement {
        let working = self.screen == Screen::Working;
        let filled = match self.screen {
            Screen::Welcome | Screen::Failed => 0.,
            Screen::Working => self.shown,
            Screen::Done => 1.,
        };
        let bars = (0..BARS).map(|bar| {
            let place = bar as f32 / (BARS - 1) as f32;
            let swell = (place * TAU / 2.).sin().powf(0.7);
            let beat = (place * 23.).sin() * 0.5 + (place * 57. + 1.3).sin() * 0.5;
            let sway = match working {
                true => (self.time * 5.2 + place * 19.).sin() * 0.22,
                false => (self.time * 1.4 + place * 9.).sin() * 0.07,
            };
            let tall = (swell * (0.52 + beat * 0.34 + sway)).clamp(0.07, 1.);
            // the bar at the edge fills by its own share, so the fill moves smoothly
            let share = (filled * BARS as f32 - bar as f32).clamp(0., 1.);
            div()
                .flex_1()
                .h(px((WAVE * tall).max(4.)))
                .rounded(px(1.5))
                .bg(blend(FAINT, ACCENT, share))
        });
        div()
            .flex()
            .items_center()
            .w_full()
            .h(px(WAVE))
            .gap(px(3.))
            .children(bars)
    }

    fn welcome(&self, cx: &mut Context<Self>) -> Div {
        let go = match (self.removes, self.known) {
            (true, _) => tr("Remove", "Удалить"),
            (false, true) => tr("Update", "Обновить"),
            (false, false) => tr("Install", "Установить"),
        };
        let ready = self.removes || engine::has_payload();
        let begin = cx.listener(|this, _: &ClickEvent, _, cx| this.begin(cx));
        let row = match (self.removes, self.known) {
            (true, _) => Some(
                check(
                    "purge",
                    tr(
                        "Settings and everything saved, too",
                        "Вместе с настройками и всем сохранённым",
                    ),
                    self.purge,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.purge = !this.purge;
                    cx.notify();
                }))
                .into_any_element(),
            ),
            (false, true) => None,
            (false, false) => Some(
                check(
                    "desktop",
                    tr("Desktop shortcut", "Ярлык на рабочем столе"),
                    self.options.desktop,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.options.desktop = !this.options.desktop;
                    cx.notify();
                }))
                .into_any_element(),
            ),
        };
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(primary("go", go, ready).when(ready, |button| button.on_click(begin)))
            .children(row)
            .when(!self.removes, |this| {
                this.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .child(label(short(&self.options.dir), QUIET).min_w_0().truncate())
                        .when(!self.known, |row| {
                            row.child(
                                link("browse", tr("Change", "Изменить"))
                                    .on_click(cx.listener(|this, _, _, cx| this.browse(cx))),
                            )
                        }),
                )
            })
    }

    fn working(&self) -> Div {
        let says = match self.shared.lock() {
            Ok(progress) => progress.label.clone(),
            Err(_) => String::new(),
        };
        div()
            .flex()
            .justify_between()
            .child(label(says, QUIET))
            .child(
                label(format!("{}%", (self.shown * 100.).round()), TEXT)
                    .font_weight(FontWeight::SEMIBOLD),
            )
    }

    fn done(&self, cx: &mut Context<Self>) -> Div {
        let quit = |_: &ClickEvent, _: &mut Window, cx: &mut App| cx.quit();
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .map(|this| match self.removes {
                true => this.child(primary("end", tr("Close", "Закрыть"), true).on_click(quit)),
                false => this
                    .child(
                        primary("open", tr("Open Kasana", "Открыть Kasana"), true)
                            .on_click(cx.listener(|this, _, _, cx| this.launch(cx))),
                    )
                    .child(secondary("end", tr("Close", "Закрыть")).on_click(quit)),
            })
    }

    fn failed(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(label(self.error.clone(), TEXT).line_clamp(3))
            .child(
                primary("retry", tr("Try again", "Повторить"), true)
                    .on_click(cx.listener(|this, _, _, cx| this.begin(cx))),
            )
            .when(self.options.update, |this| {
                // a failed update leaves the old version whole, and it can be opened from here
                this.child(
                    secondary("open", tr("Open Kasana", "Открыть Kasana"))
                        .on_click(cx.listener(|this, _, _, cx| this.launch(cx))),
                )
            })
    }
}

impl Render for Setup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let foot = match self.screen {
            Screen::Welcome => self.welcome(cx),
            Screen::Working => self.working(),
            Screen::Done => self.done(cx),
            Screen::Failed => self.failed(cx),
        };
        let logo = img(ImageSource::Resource(Resource::Embedded("logo.png".into())))
            .size(px(56.))
            .flex_none();
        let name = div()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_size(px(26.))
                    .line_height(relative(1.2))
                    .font_weight(FontWeight::BOLD)
                    .child("Kasana"),
            )
            .child(label(self.says(), QUIET));
        div()
            .size_full()
            .flex()
            .flex_col()
            .font_family("Inter")
            .bg(rgb(GROUND))
            .text_color(rgb(TEXT))
            .border_1()
            .border_color(rgb(EDGE))
            .child(self.bar())
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .px(MARGIN)
                    .pt(px(16.))
                    .gap(px(40.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(16.))
                            .child(logo)
                            .child(name),
                    )
                    .child(self.wave()),
            )
            .child(div().px(MARGIN).pb(MARGIN).child(foot.with_animation(
                ("screen", self.screen as usize),
                Animation::new(Duration::from_millis(280)).with_easing(ease_out_quint()),
                |foot, share| foot.opacity(share).relative().top(px((1. - share) * 8.)),
            )))
    }
}

fn blend(from: u32, to: u32, share: f32) -> Hsla {
    let (from, to) = (rgb(from), rgb(to));
    let mix = |one: f32, other: f32| one + (other - one) * share;
    gpui::Rgba {
        r: mix(from.r, to.r),
        g: mix(from.g, to.g),
        b: mix(from.b, to.b),
        a: 1.,
    }
    .into()
}

fn label(text: impl Into<SharedString>, color: u32) -> Div {
    div()
        .text_size(px(13.))
        .line_height(px(18.))
        .text_color(rgb(color))
        .child(text.into())
}

fn button(id: &'static str, text: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w_full()
        .h(px(42.))
        .rounded(RADIUS)
        .text_size(px(14.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
}

fn primary(id: &'static str, text: &'static str, ready: bool) -> Stateful<Div> {
    button(id, text)
        .bg(rgb(TEXT))
        .text_color(rgb(GROUND))
        .map(|button| match ready {
            true => button
                .cursor_pointer()
                .hover(|style| style.bg(rgb(0xdc_dc_e0)))
                .active(|style| style.bg(rgb(0xc4_c5_ca))),
            false => button.opacity(0.35),
        })
}

fn secondary(id: &'static str, text: &'static str) -> Stateful<Div> {
    button(id, text)
        .bg(rgb(RAISED))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(EDGE)))
}

fn link(id: &'static str, text: &'static str) -> Stateful<Div> {
    label(text, TEXT)
        .id(id)
        .flex_none()
        .cursor_pointer()
        .hover(|style| style.text_color(rgb(QUIET)))
}

fn check(id: &'static str, text: &'static str, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(10.))
        .cursor_pointer()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(18.))
                .rounded(px(4.))
                .border_1()
                .border_color(rgb(if on { TEXT } else { FAINT }))
                .when(on, |this| {
                    this.bg(rgb(TEXT)).child(
                        svg()
                            .path("check.svg")
                            .size(px(12.))
                            .text_color(rgb(GROUND)),
                    )
                }),
        )
        .child(label(text, TEXT))
}

fn control(id: &'static str, icon: &'static str, area: WindowControlArea) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(RADIUS)
        .window_control_area(area)
        .hover(|style| style.bg(rgb(EDGE)))
        .child(svg().path(icon).size(px(14.)).text_color(rgb(QUIET)))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// The folder with the user's own part folded to `~`.
fn short(dir: &Path) -> String {
    let home = std::env::var_os("USERPROFILE").unwrap_or_default();
    match dir.strip_prefix(&home) {
        Ok(rest) if !home.is_empty() => format!(r"~\{}", rest.display()),
        _ => dir.display().to_string(),
    }
}

fn darken(window: &Window) {
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};

    let Ok(RawWindowHandle::Win32(handle)) =
        HasWindowHandle::window_handle(window).map(|handle| handle.as_raw())
    else {
        return;
    };
    let on: i32 = 1;
    // SAFETY: the window is open, and the value is as long as it says.
    unsafe {
        DwmSetWindowAttribute(
            handle.hwnd.get() as *mut std::ffi::c_void,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&raw const on).cast(),
            size_of::<i32>() as u32,
        );
    }
}

pub fn open(args: Vec<String>) {
    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            Assets::load_fonts(cx).ok();
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    size(WIDTH, HEIGHT),
                    cx,
                ))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Kasana".into()),
                    appears_transparent: true,
                    traffic_light_position: Some(point(px(-100.), px(-100.))),
                }),
                is_resizable: false,
                ..Default::default()
            };
            let opened = cx.open_window(options, move |window, cx| {
                darken(window);
                cx.new(|cx| Setup::new(&args, cx))
            });
            cx.spawn(async move |cx| {
                if opened.await.is_err() {
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.on_window_closed(|cx, _| cx.quit()).detach();
        });
}
