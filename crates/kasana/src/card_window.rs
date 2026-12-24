//! The track card in a window of its own: above every other window, on any monitor. It stands only
//! beside the main window or the mini player, so closing Kasana, to the tray too, leaves nothing
//! behind.

use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    App, Bounds, Global, Pixels, Point, TitlebarOptions, WindowBackgroundAppearance, WindowBounds,
    WindowKind, WindowOptions, point, px, size,
};
use state::Kasana;
use views::{FloatingCard, LEAST_CARD, MiniPlayer, Root};

/// How far the card stands from the screen's corner while nothing says where else.
const MARGIN: Pixels = px(24.);

/// Set while the window is on its way, so nothing opens a second one meanwhile.
struct Opening;

impl Global for Opening {}

/// Keeps the card's window in step with the settings, the track and the app's own windows.
pub fn install(cx: &mut App) {
    let Kasana {
        settings, playback, ..
    } = Kasana::global(cx);
    let (settings, playback) = (settings.clone(), playback.clone());
    cx.observe(&settings, |_, cx| cx.defer(sync)).detach();
    cx.observe(&playback, |_, cx| cx.defer(sync)).detach();
    cx.on_window_closed(|cx, _| cx.defer(sync)).detach();
}

/// Opens the card's window where it is wanted and closes it where it is not.
pub fn sync(cx: &mut App) {
    let card = Kasana::global(cx).settings.read(cx).track_card();
    let track = Kasana::global(cx).playback.read(cx).shown_track(cx);
    let mut beside = None;
    let mut open = Vec::new();
    for window in cx.windows() {
        if window.downcast::<Root>().is_some() || window.downcast::<MiniPlayer>().is_some() {
            beside = Some(window);
        } else if window.downcast::<FloatingCard>().is_some() {
            open.push(window);
        }
    }
    let wanted = card.shown && card.on_top && track.is_some() && crate::offscreen::size().is_none();
    match (beside.filter(|_| wanted), open.is_empty()) {
        (Some(beside), true) if !cx.has_global::<Opening>() => {
            let inside = beside
                .update(cx, |_, window, _| window.bounds())
                .ok()
                .filter(|_| card.x >= 0. && card.y >= 0.)
                .map(|frame| frame.origin + point(px(card.x), px(card.y)));
            show(inside, cx);
        }
        (None, false) => {
            for window in open {
                window
                    .update(cx, |_, window, _| window.remove_window())
                    .ok();
            }
        }
        _ => {}
    }
}

/// Opens the window where it stood last, else at `inside`, the card's place in the app.
fn show(inside: Option<Point<Pixels>>, cx: &mut App) {
    let settings = Kasana::global(cx).settings.read(cx);
    let card = settings.track_card();
    let zoom = settings.interface_scale();
    let battery_saver = settings.battery_saver();
    let least = LEAST_CARD.map(|side| side * zoom);
    let (placement, display_id) = state::card_window_placement(least, cx)
        .map(|(placement, display)| (placement, Some(display)))
        .unwrap_or_else(|| {
            let size = size(px(card.width), px(card.height)).map(|side| side * zoom);
            let origin = inside.or_else(|| {
                let area = cx.primary_display()?.visible_bounds();
                let far = area.bottom_right();
                Some(point(
                    far.x - size.width - MARGIN,
                    far.y - size.height - MARGIN,
                ))
            });
            let bounds = Bounds::new(origin.unwrap_or_default(), size);
            (WindowBounds::Windowed(bounds), None)
        });

    cx.set_global(Opening);
    let opening = cx.open_window(
        WindowOptions {
            window_bounds: Some(placement),
            display_id,
            kind: WindowKind::PopUp,
            focus: false,
            titlebar: Some(TitlebarOptions {
                title: Some(i18n::t!("track-card")),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            // The card moves and resizes its window itself, and only while it is unlocked.
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            // It is hardly ever the active window, and its lyrics and spectrum move all the time.
            inactive_frame_interval: battery_saver,
            app_id: Some(crate::assets::app_id().into()),
            ..Default::default()
        },
        |window, cx| {
            state::remember_card_window(window, cx);
            cx.new(|cx| FloatingCard::alone(Rc::new(carrier::Pointer::default()), window, cx))
        },
    );
    cx.spawn(async move |cx| {
        let opened = opening.await;
        cx.update(|cx| {
            if cx.has_global::<Opening>() {
                cx.remove_global::<Opening>();
            }
            match opened {
                // Kasana may have been closed while the window was on its way.
                Ok(_) => cx.defer(sync),
                Err(error) => log::error!("window: cannot open the track card: {error:#}"),
            }
        });
    })
    .detach();
}

/// Windows places a window where it is told, on whichever monitor the pointer is.
#[cfg(windows)]
mod carrier {
    use std::cell::Cell;
    use std::ffi::c_void;

    use gpui::{App, Window};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use views::{Carrier, Hold, LEAST_CARD};
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetWindowRect, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
    };

    /// Where the pointer and the window were as the drag began, in the screen's own pixels.
    #[derive(Default)]
    pub struct Pointer(Cell<Option<(POINT, RECT)>>);

    fn handle(window: &Window) -> Option<*mut c_void> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as *mut c_void),
            _ => None,
        }
    }

    fn pointer() -> Option<POINT> {
        let mut at = POINT { x: 0, y: 0 };
        // SAFETY: the call only writes the point handed to it.
        (unsafe { GetCursorPos(&mut at) } != 0).then_some(at)
    }

    impl Carrier for Pointer {
        fn grab(&self, window: &Window) {
            let mut frame = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            // SAFETY: the handle is this window's own, and the call only writes the frame.
            let read = handle(window)
                .is_some_and(|handle| unsafe { GetWindowRect(handle, &mut frame) != 0 });
            self.0.set(pointer().filter(|_| read).map(|at| (at, frame)));
        }

        fn carry(&self, hold: Hold, window: &Window, cx: &mut App) {
            let (Some((from, frame)), Some(at), Some(handle)) =
                (self.0.get(), pointer(), handle(window))
            else {
                return;
            };
            let (x, y) = (at.x - from.x, at.y - from.y);
            let mut to = frame;
            let mut flags = SWP_NOACTIVATE | SWP_NOZORDER;
            match hold {
                Hold::Whole => {
                    to.left += x;
                    to.top += y;
                    // a monitor of another scale resizes the window itself
                    flags |= SWP_NOSIZE;
                }
                Hold::Corner { right, bottom } => {
                    let scale = window.scale_factor();
                    let wide = (f32::from(LEAST_CARD.width) * scale) as i32;
                    let tall = (f32::from(LEAST_CARD.height) * scale) as i32;
                    match right {
                        true => to.right = (to.right + x).max(to.left + wide),
                        false => to.left = (to.left + x).min(to.right - wide),
                    }
                    match bottom {
                        true => to.bottom = (to.bottom + y).max(to.top + tall),
                        false => to.top = (to.top + y).min(to.bottom - tall),
                    }
                }
            }
            // On a turn of its own, since the window reports its new frame to the app.
            cx.spawn(async move |_| {
                // SAFETY: the window belongs to this thread. One closed meanwhile only fails.
                unsafe {
                    SetWindowPos(
                        handle,
                        std::ptr::null_mut(),
                        to.left,
                        to.top,
                        to.right - to.left,
                        to.bottom - to.top,
                        flags,
                    )
                };
            })
            .detach();
        }
    }
}

/// Elsewhere the system carries the window from the first move until the button is let go.
#[cfg(not(windows))]
mod carrier {
    use std::cell::Cell;

    use gpui::{App, ResizeEdge, Window};
    use views::{Carrier, Hold};

    /// Whether the drag has been handed to the system.
    #[derive(Default)]
    pub struct Pointer(Cell<bool>);

    impl Carrier for Pointer {
        fn grab(&self, _: &Window) {
            self.0.set(false);
        }

        fn carry(&self, hold: Hold, window: &Window, _: &mut App) {
            if self.0.replace(true) {
                return;
            }
            match hold {
                Hold::Whole => window.start_window_move(),
                Hold::Corner { right, bottom } => {
                    window.start_window_resize(match (right, bottom) {
                        (false, false) => ResizeEdge::TopLeft,
                        (true, false) => ResizeEdge::TopRight,
                        (false, true) => ResizeEdge::BottomLeft,
                        (true, true) => ResizeEdge::BottomRight,
                    })
                }
            }
        }
    }
}
