use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::prelude::*;
use gpui::{App, Bounds, Hsla, Pixels, Window, bounds, canvas, fill, point, px, size};

use crate::motion::{animates, paced};
use crate::theme::ActiveTheme as _;

/// How long a short run takes, and how much longer one of `FAR` or more does.
const SPAN: Duration = Duration::from_millis(420);
const LONGER: Duration = Duration::from_millis(180);
const FAR: f32 = 600.;
/// The share of the run spent stretching, before the drop lets go of where it was.
const STRETCH: f32 = 0.42;
/// How much the drop thins on each side while it is stretched.
const THIN: Pixels = px(2.);

/// The highlight behind the chosen row of a column. When another row is chosen it runs over to
/// it like water: it stretches until it covers both, then lets go of the old one.
///
/// A view keeps one, calls [`Pour::begin`] each render, draws [`Pour::drop_of`] as the first
/// child of a `relative` column and hands a clone to the buttons with `Button::poured`.
#[derive(Clone, Default)]
pub struct Pour(Rc<RefCell<Flow>>);

#[derive(Default)]
struct Flow {
    /// Where the chosen row drew this frame, in window coordinates.
    chosen: Option<Bounds<Pixels>>,
    /// Where the drop rests or is heading, and where its run started, both within the column.
    to: Option<Bounds<Pixels>>,
    from: Bounds<Pixels>,
    began: Option<Instant>,
}

impl Pour {
    /// Forgets the last frame's chosen row, so a column with none draws no drop.
    pub fn begin(&self) {
        self.0.borrow_mut().chosen = None;
    }

    pub(crate) fn land(&self, at: Bounds<Pixels>) {
        self.0.borrow_mut().chosen = Some(at);
    }

    /// The drop itself. It is drawn before the rows and painted after they are measured.
    pub fn drop_of(&self, color: Hsla) -> impl IntoElement {
        let flow = self.0.clone();
        canvas(
            |_, _, _| {},
            move |column, _, window: &mut Window, cx: &mut App| {
                let mut flow = flow.borrow_mut();
                let Some(chosen) = flow.chosen else {
                    flow.to = None;
                    return;
                };
                let next = bounds(chosen.origin - column.origin, chosen.size);
                let (shown, running) = flow.step(next, animates(cx));
                if running {
                    window.request_animation_frame();
                }
                let at = bounds(column.origin + shown.origin, shown.size);
                window.paint_quad(fill(at, color).corner_radii(cx.theme().radius));
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

impl Flow {
    /// Where the drop draws now that the chosen row is at `next`, and whether it is still running.
    fn step(&mut self, next: Bounds<Pixels>, moving: bool) -> (Bounds<Pixels>, bool) {
        let now = Instant::now();
        match self.to {
            // Another row. A row that only changed width, as the sidebar is resized, is
            // followed without a run.
            Some(to) if (to.origin.y - next.origin.y).abs() > next.size.height / 2. => {
                self.from = self.drawn(now).0;
                self.began = moving.then_some(now);
            }
            Some(_) => {}
            None => self.began = None,
        }
        self.to = Some(next);
        let (shown, running) = self.drawn(now);
        if !running {
            self.began = None;
        }
        (shown, running)
    }

    fn drawn(&self, now: Instant) -> (Bounds<Pixels>, bool) {
        let to = self.to.unwrap_or_default();
        let Some(began) = self.began else {
            return (to, false);
        };
        let far = (f32::from((to.origin.y - self.from.origin.y).abs()) / FAR).min(1.);
        let span = paced(SPAN + LONGER.mul_f32(far));
        let progress = now.duration_since(began).as_secs_f32() / span.as_secs_f32();
        if progress >= 1. {
            return (to, false);
        }
        (poured(self.from, to, progress), true)
    }
}

/// The drop `progress` of the way from one row to another, through a shape covering both.
fn poured(from: Bounds<Pixels>, to: Bounds<Pixels>, progress: f32) -> Bounds<Pixels> {
    let top = from.origin.y.min(to.origin.y);
    let bottom = (from.origin.y + from.size.height).max(to.origin.y + to.size.height);
    let middle = bounds(
        point(to.origin.x + THIN, top),
        size(to.size.width - THIN * 2., bottom - top),
    );
    match progress < STRETCH {
        true => between(from, middle, (progress / STRETCH).powi(2)),
        false => between(
            middle,
            to,
            1. - (1. - (progress - STRETCH) / (1. - STRETCH)).powi(4),
        ),
    }
}

fn between(from: Bounds<Pixels>, to: Bounds<Pixels>, t: f32) -> Bounds<Pixels> {
    let mix = |a: Pixels, b: Pixels| a + (b - a) * t;
    bounds(
        point(
            mix(from.origin.x, to.origin.x),
            mix(from.origin.y, to.origin.y),
        ),
        size(
            mix(from.size.width, to.size.width),
            mix(from.size.height, to.size.height),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(top: f32) -> Bounds<Pixels> {
        bounds(point(px(0.), px(top)), size(px(100.), px(30.)))
    }

    #[test]
    fn the_drop_covers_both_rows_before_letting_go() {
        let middle = poured(row(0.), row(90.), STRETCH);
        assert_eq!(middle.origin.y, px(0.));
        assert_eq!(middle.size.height, px(120.));
        assert_eq!(poured(row(0.), row(90.), 1.), row(90.));
    }
}
