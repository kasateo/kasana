//! The drawings on the slides of a recap: the bars of its months or days with a cover riding on
//! each month, the hours of the day around a clock, and a calendar of every day.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    AnyElement, BorderStyle, Bounds, Hsla, PathBuilder, Pixels, Point, SharedString, Window,
    canvas, fill, point, px, quad, size,
};
use jiff::civil::{Date, date};
use logic::recap::{Period, Recap, weekday};

use super::sheet::{Frame, Sheet};
use super::slides::{block, short};

/// How strongly a day with hardly any music shows next to the busiest one.
const FAINTEST: f32 = 0.24;
/// The colour of an empty bar, hour or day, as a share of the text colour.
const EMPTY: f32 = 0.07;
/// How strongly a bar that is not the highest one shows, as a share of the text colour.
const QUIET: f32 = 0.2;
/// The air between two hours of the clock, as a share of an hour.
const HOUR_GAP: f32 = 0.16;
/// How many straight lines one edge of an hour is drawn with.
const EDGE: usize = 6;

/// How the bars of the months or days stand on a sheet, in units.
struct Bars {
    step: f32,
    width: f32,
    foot: f32,
    most: f32,
}

impl Bars {
    fn of(sheet: Sheet, count: usize) -> Self {
        let step = sheet.room() / count as f32;
        let months = count == 12;
        Self {
            step,
            width: match months {
                true => sheet.pick(72., 28.),
                false => step * 0.7,
            },
            foot: sheet.pick(640., 748.),
            most: match months {
                true => sheet.pick(146., 250.),
                false => sheet.pick(210., 330.),
            },
        }
    }

    fn x(&self, sheet: Sheet, index: usize) -> f32 {
        sheet.margin() + index as f32 * self.step + (self.step - self.width) / 2.
    }
}

/// When the bar at `index` starts to grow, and when its cover sets off.
fn turn(index: usize) -> f32 {
    0.35 + index as f32 * 0.035
}

/// Where the cover of every month's top song rides on the month's bar.
pub(super) fn month_spots(
    recap: &Recap,
    sheet: Sheet,
    mut put: impl FnMut(Option<&Arc<str>>, f32, f32, f32, f32),
) {
    let Period::Year(_) = recap.period else {
        return;
    };
    let bars = Bars::of(sheet, recap.months.len());
    let top = most(recap.months.iter().map(|month| month.time));
    for (index, month) in recap.months.iter().enumerate() {
        let Some(song) = &month.song else {
            continue;
        };
        let height = bars.most * share(month.time, top);
        put(
            song.cover.as_ref(),
            bars.x(sheet, index),
            bars.foot - height - bars.width - sheet.pick(8., 5.),
            bars.width,
            turn(index) * 0.6,
        );
    }
}

/// The time by month of a year, or by day of a month.
pub(super) fn spread(recap: &Recap, frame: &Frame) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let times: Vec<(SharedString, Duration)> = match recap.period {
        Period::Year(_) => recap
            .months
            .iter()
            .enumerate()
            .map(|(index, month)| {
                let label = i18n::lookup(&format!("month-{}", index + 1), None);
                (label, month.time)
            })
            .collect(),
        Period::Month(..) => {
            let (first, end) = recap.period.days();
            let every = sheet.pick(1, 5);
            first
                .series(jiff::Span::new().days(1))
                .take_while(|day| *day < end)
                .map(|day| {
                    let shown = day.day() == 1 || day.day() % every == 0;
                    let label = match shown {
                        true => day.day().to_string(),
                        false => String::new(),
                    };
                    let time = recap
                        .days
                        .iter()
                        .find(|held| held.date == day)
                        .map_or(Duration::ZERO, |held| held.time);
                    (label.into(), time)
                })
                .collect()
        }
    };
    let bars = Bars::of(sheet, times.len());
    let top = most(times.iter().map(|(_, time)| *time));
    let best = times.iter().position(|(_, time)| *time == top);
    let ridden = matches!(recap.period, Period::Year(_));
    let mut drawn = Vec::new();
    for (index, (label, time)) in times.into_iter().enumerate() {
        let delay = turn(index);
        let x = bars.x(sheet, index);
        let whole = bars.most * share(time, top);
        let height = (whole * frame.grown(delay, 1.)).max(3.);
        let highest = best == Some(index);
        let color = match (highest, time.is_zero()) {
            (true, false) => frame.accent,
            (_, true) => frame.theme.foreground.opacity(EMPTY),
            _ => frame.theme.foreground.opacity(QUIET),
        };
        drawn.push(
            block(sheet, x, bars.foot - height, bars.width, height, color)
                .rounded(px(2.))
                .into_any_element(),
        );
        let small = sheet.pick(15., 11.);
        let named = match highest {
            true => frame.quiet(small).colored(frame.theme.foreground),
            false => frame.quiet(small),
        };
        let wide = bars.step.max(sheet.pick(40., 34.));
        let left = x + (bars.width - wide) / 2.;
        drawn.push(
            frame
                .line(left, bars.foot + 8., wide, delay, named)
                .text_center()
                .child(label)
                .into_any_element(),
        );
        if highest && !time.is_zero() {
            let over = match ridden {
                true => bars.width + sheet.pick(8., 5.),
                false => 0.,
            };
            let wide = sheet.pick(120., 80.);
            let left = (x + (bars.width - wide) / 2.)
                .clamp(sheet.margin(), sheet.margin() + sheet.room() - wide);
            drawn.push(
                frame
                    .line(
                        left,
                        bars.foot - whole - over - sheet.pick(28., 21.),
                        wide,
                        delay + 0.5,
                        frame.plain(sheet.pick(16., 13.)).colored(frame.accent),
                    )
                    .text_center()
                    .child(short(time))
                    .into_any_element(),
            );
        }
    }
    drawn
}

/// The hours of the day around a clock, midnight on top, each as long as its share of the music.
pub(super) fn clock(recap: &Recap, frame: &Frame) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let (x, y, inner, outer) = sheet.pick((350., 388., 92., 262.), (240., 286., 58., 160.));
    let center = (sheet.x(x), sheet.y(y));
    let (from, reach) = (sheet.span(inner), sheet.span(outer - inner));
    let top = most(recap.hours.iter().copied());
    let favourite = recap.favourite_hour();
    let petals: Vec<(f32, Hsla)> = recap
        .hours
        .iter()
        .enumerate()
        .map(|(hour, time)| {
            let grown = frame.grown(0.1 + hour as f32 * 0.022, 1.1);
            let length = (share(*time, top) * reach).max(sheet.span(4.)) * grown;
            let color = match favourite == Some(hour) {
                true => frame.accent,
                false => frame.theme.foreground.opacity(QUIET),
            };
            (length, color)
        })
        .collect();
    let mut drawn = vec![
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let middle = bounds.origin + point(px(center.0), px(center.1));
                for (hour, (length, color)) in petals.into_iter().enumerate() {
                    petal(middle, hour, from, from + length, color, window);
                }
            },
        )
        .absolute()
        .inset_0()
        .into_any_element(),
    ];
    let small = sheet.pick(17., 13.);
    let ring = outer + sheet.pick(20., 15.);
    for (hour, across, down) in [(0, 0., -1.), (6, 1., 0.), (12, 0., 1.), (18, -1., 0.)] {
        let wide = 40.;
        drawn.push(
            frame
                .line(
                    x + across * ring - wide / 2.,
                    y + down * ring - small * 0.7,
                    wide,
                    0.4,
                    frame.quiet(small),
                )
                .text_center()
                .child(hour.to_string())
                .into_any_element(),
        );
    }
    drawn
}

/// Paints one hour of the clock between two distances from its middle.
fn petal(middle: Point<Pixels>, hour: usize, from: f32, to: f32, color: Hsla, window: &mut Window) {
    let turn = |share: f32| (hour as f32 + share) / 24. * TAU - FRAC_PI_2;
    let (start, end) = (turn(HOUR_GAP / 2.), turn(1. - HOUR_GAP / 2.));
    let at = |radius: f32, step: usize| {
        let angle = start + (end - start) * step as f32 / EDGE as f32;
        middle + point(px(radius * angle.cos()), px(radius * angle.sin()))
    };
    let mut path = PathBuilder::fill();
    path.move_to(at(from, 0));
    for step in 0..=EDGE {
        path.line_to(at(to, step));
    }
    for step in (0..=EDGE).rev() {
        path.line_to(at(from, step));
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

/// One day of the calendar: where it stands on the stage in pixels and how it is filled.
struct Cell {
    bounds: Bounds<Pixels>,
    fill: Hsla,
    outlined: f32,
}

/// Every day of the period, the more music the stronger, the longest streak outlined and the
/// busiest day in the text colour.
pub(super) fn calendar(recap: &Recap, frame: &Frame) -> Vec<AnyElement> {
    match recap.period {
        Period::Year(year) => year_calendar(recap, year, frame),
        Period::Month(year, month) => month_calendar(recap, date(year, month, 1), frame),
    }
}

/// The days of a year, by week across a wide sheet and by month down a tall one.
fn year_calendar(recap: &Recap, year: i16, frame: &Frame) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let labels = sheet.pick(0., 40.);
    let across = sheet.pick(54., 31.);
    let step = (sheet.room() - labels) / across;
    let (side, down) = (step * 0.84, sheet.pick(step, 17.));
    let (left, top) = (sheet.margin() + labels, sheet.pick(184., 158.));
    let shift = weekday(date(year, 1, 1));
    let mut cells = Vec::with_capacity(366);
    let mut drawn = Vec::new();
    let (first, end) = recap.period.days();
    let shades = Shades::of(recap, frame);
    for (index, day) in first
        .series(jiff::Span::new().days(1))
        .take_while(|day| *day < end)
        .enumerate()
    {
        let (column, row) = match sheet.tall {
            false => ((index + shift) / 7, (index + shift) % 7),
            true => (
                usize::from(day.day().unsigned_abs() - 1),
                usize::from(day.month().unsigned_abs() - 1),
            ),
        };
        let shown = frame.grown(0.1 + (column + row) as f32 * 0.012, 0.6);
        let (x, y) = (left + column as f32 * step, top + row as f32 * down);
        cells.push(shades.cell(day, sheet, x, y, side, shown));
        if day.day() == 1 {
            let label = i18n::lookup(&format!("month-{}", day.month()), None);
            let small = sheet.pick(15., 12.);
            let (x, y, wide) = match sheet.tall {
                false => (x, top - 28., 4. * step),
                true => (sheet.margin(), y - 3., labels),
            };
            drawn.push(
                frame
                    .line(x, y, wide, 0.1 + row as f32 * 0.02, frame.quiet(small))
                    .child(label)
                    .into_any_element(),
            );
        }
    }
    drawn.push(painted(cells, frame.theme.foreground));
    drawn
}

/// The days of a month under its weekdays, each with its number.
fn month_calendar(recap: &Recap, first: Date, frame: &Frame) -> Vec<AnyElement> {
    let sheet = frame.sheet;
    let (left, top, step) = month_grid(sheet);
    let side = step * 0.9;
    let shift = weekday(first);
    let shades = Shades::of(recap, frame);
    let (_, end) = recap.period.days();
    let mut cells = Vec::with_capacity(31);
    let mut drawn = Vec::new();
    for (index, day) in first
        .series(jiff::Span::new().days(1))
        .take_while(|day| *day < end)
        .enumerate()
    {
        let (column, row) = ((index + shift) % 7, (index + shift) / 7);
        let delay = 0.1 + (column + row) as f32 * 0.04;
        let (x, y) = (left + column as f32 * step, top + row as f32 * step);
        let cell = shades.cell(day, sheet, x, y, side, frame.grown(delay, 0.6));
        let small = sheet.pick(17., 15.);
        let color = match cell.fill.a > 0.6 {
            true => frame.theme.background.opacity(0.9),
            false => frame.theme.foreground.opacity(0.7),
        };
        cells.push(cell);
        drawn.push(
            frame
                .line(
                    x + 8.,
                    y + 5.,
                    side - 8.,
                    delay,
                    frame.plain(small).colored(color),
                )
                .child(day.day().to_string())
                .into_any_element(),
        );
    }
    drawn.insert(0, painted(cells, frame.theme.foreground));
    drawn
}

/// Where the days of a month start on the sheet, and how far one is from the next.
fn month_grid(sheet: Sheet) -> (f32, f32, f32) {
    sheet.pick((64., 160., 72.), (24., 150., 61.7))
}

fn painted(cells: Vec<Cell>, outline: Hsla) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            for cell in cells {
                let place = Bounds {
                    origin: bounds.origin + cell.bounds.origin,
                    size: cell.bounds.size,
                };
                let round = px(2.);
                match cell.outlined > 0. {
                    true => window.paint_quad(quad(
                        place,
                        round,
                        cell.fill,
                        px(1.5),
                        outline.opacity(cell.outlined),
                        BorderStyle::Solid,
                    )),
                    false => window.paint_quad(fill(place, cell.fill).corner_radii(round)),
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

/// How the days are filled.
struct Shades<'a> {
    recap: &'a Recap,
    top: Duration,
    accent: Hsla,
    foreground: Hsla,
    /// How much of the streak's outline shows.
    outline: f32,
}

impl<'a> Shades<'a> {
    fn of(recap: &'a Recap, frame: &Frame) -> Self {
        Self {
            recap,
            top: most(recap.days.iter().map(|day| day.time)),
            accent: frame.accent,
            foreground: frame.theme.foreground,
            outline: frame.entered(1.1),
        }
    }

    fn cell(&self, day: Date, sheet: Sheet, x: f32, y: f32, side: f32, shown: f32) -> Cell {
        let held = self
            .recap
            .days
            .binary_search_by_key(&day, |held| held.date)
            .ok()
            .map(|index| self.recap.days[index]);
        let busiest = self
            .recap
            .busiest
            .as_ref()
            .is_some_and(|busiest| busiest.day.date == day);
        let streak = self
            .recap
            .streak
            .is_some_and(|streak| streak.first <= day && day <= streak.last);
        let color = match held {
            _ if busiest => self.foreground,
            // the root keeps the ordinary days apart under one very long one
            Some(held) => {
                let level = share(held.time, self.top).sqrt();
                self.accent.opacity(FAINTEST + (1. - FAINTEST) * level)
            }
            None => self.foreground.opacity(EMPTY),
        };
        let side = sheet.span(side);
        Cell {
            bounds: Bounds {
                origin: point(px(sheet.x(x)), px(sheet.y(y))),
                size: size(px(side), px(side)),
            },
            fill: color.opacity(shown),
            outlined: match streak && !busiest {
                true => self.outline,
                false => 0.,
            },
        }
    }
}

/// Where the cover of the busiest day's song stands.
pub(super) fn busiest_place(sheet: Sheet, recap: &Recap) -> (f32, f32, f32) {
    match recap.period {
        Period::Year(_) => sheet.pick((640., 428., 168.), (24., 560., 116.)),
        Period::Month(..) => sheet.pick((640., 366., 168.), (24., 662., 100.)),
    }
}

/// Where a fact about the days stands and how much room it has: the busiest day beside its
/// cover when there is one, the longest streak apart from it.
pub(super) fn fact_place(
    sheet: Sheet,
    recap: &Recap,
    busiest: bool,
    covered: bool,
) -> (f32, f32, f32) {
    let right = sheet.margin() + sheet.room();
    if !busiest {
        let (x, y) = match recap.period {
            Period::Year(_) => sheet.pick((64., 438.), (24., 400.)),
            Period::Month(..) => sheet.pick((640., 170.), (24., 540.)),
        };
        let end = match (recap.period, sheet.tall) {
            (Period::Year(_), false) => 600.,
            _ => right,
        };
        return (x, y, end - x);
    }
    let (x, y, side) = busiest_place(sheet, recap);
    let beside = match covered {
        true => side + sheet.pick(24., 16.),
        false => 0.,
    };
    (x + beside, y + sheet.pick(12., 2.), right - x - beside)
}

fn most(times: impl Iterator<Item = Duration>) -> Duration {
    times.max().unwrap_or_default()
}

fn share(time: Duration, top: Duration) -> f32 {
    match top.is_zero() {
        true => 0.,
        false => time.as_secs_f32() / top.as_secs_f32(),
    }
}
