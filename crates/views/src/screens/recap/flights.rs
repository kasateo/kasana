//! The covers of the recap. They are one set for the whole story: when a slide gives way to the
//! next, every cover both show flies to its new place, the rest fade away and new ones fade in.

use std::sync::Arc;

use gpui::prelude::*;
use gpui::{AnyElement, App, SharedString, Window, div, px};
use ui::{ActiveTheme as _, Artwork, ease_out_expo};

/// How long a cover flies, and how long one takes to fade out, in seconds.
const FLIGHT: f32 = 1.;
const FADE: f32 = 0.28;
/// How much of its size a cover starts from as it fades in and shrinks to as it fades out.
const SMALL: f32 = 0.82;
/// How long a picture that has just loaded takes to show, in seconds.
const REVEAL: f32 = 0.35;
/// How long a cover waits for its picture before a stand-in is drawn, in seconds.
const PATIENCE: f32 = 2.;
/// The size every cover is decoded at, and the one a cover drawn larger than `LARGE_FROM` is
/// decoded at besides, in pixels.
const SAMPLE: f32 = 180.;
const LARGE_SAMPLE: f32 = 460.;
const LARGE_FROM: f32 = 200.;

/// Tells the covers on the stage apart. The wall shows some more than once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Key {
    pub cover: Arc<str>,
    pub copy: usize,
}

/// Where a cover stands on the stage in pixels, and how much of it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    pub x: f32,
    pub y: f32,
    pub side: f32,
    pub shown: f32,
}

impl Place {
    fn towards(self, to: Self, by: f32) -> Self {
        let mix = |from: f32, to: f32| from + (to - from) * by;
        Self {
            x: mix(self.x, to.x),
            y: mix(self.y, to.y),
            side: mix(self.side, to.side),
            shown: mix(self.shown, to.shown),
        }
    }

    /// The same place seen from a little further away, with nothing showing.
    fn faded(self) -> Self {
        let inset = self.side * (1. - SMALL) / 2.;
        Self {
            x: self.x + inset,
            y: self.y + inset,
            side: self.side * SMALL,
            shown: 0.,
        }
    }
}

/// A place a slide has for a cover, and how long the cover waits before it sets off.
#[derive(Clone, Debug)]
pub(super) struct Spot {
    pub key: Key,
    pub place: Place,
    pub delay: f32,
}

struct Flyer {
    key: Key,
    from: Place,
    at: Place,
    /// When it set off and how long it waited, on the clock of the flights.
    start: f32,
    delay: f32,
    /// Whether no slide wants it any more.
    leaving: bool,
    /// How much of its picture has been revealed since it loaded, and since when it waits.
    revealed: f32,
    since: f32,
}

/// Every cover on the stage and where it is.
#[derive(Default)]
pub(super) struct Flights {
    flyers: Vec<Flyer>,
    clock: f32,
}

impl Flights {
    /// Sends the covers to the places of a new slide from wherever they are.
    pub fn send(&mut self, spots: &[Spot]) {
        let mut held = std::mem::take(&mut self.flyers);
        let mut arriving = Vec::with_capacity(spots.len());
        for spot in spots {
            let known = held.iter().position(|flyer| flyer.key == spot.key);
            arriving.push(match known {
                Some(index) => {
                    let flyer = held.swap_remove(index);
                    Flyer {
                        from: flyer.at,
                        start: self.clock,
                        delay: spot.delay,
                        leaving: false,
                        ..flyer
                    }
                }
                None => Flyer {
                    key: spot.key.clone(),
                    from: spot.place.faded(),
                    at: spot.place.faded(),
                    start: self.clock,
                    delay: spot.delay,
                    leaving: false,
                    revealed: 0.,
                    since: self.clock,
                },
            });
        }
        // The ones on their way out are drawn first, so those that stay pass over them.
        self.flyers = held
            .into_iter()
            .filter(|flyer| flyer.at.shown > 0.)
            .map(|flyer| match flyer.leaving {
                true => flyer,
                false => Flyer {
                    from: flyer.at,
                    start: self.clock,
                    delay: 0.,
                    leaving: true,
                    ..flyer
                },
            })
            .collect();
        self.flyers.append(&mut arriving);
    }

    /// Puts every cover where it is headed at once, for motion that is reduced.
    pub fn land(&mut self) {
        self.flyers.retain(|flyer| !flyer.leaving);
        for flyer in &mut self.flyers {
            flyer.start = self.clock - FLIGHT - flyer.delay;
            flyer.revealed = 1.;
        }
    }

    /// Moves every cover on by `step` seconds towards the places the slide on screen has now.
    pub fn advance(&mut self, spots: &[Spot], step: f32) {
        self.clock += step;
        let clock = self.clock;
        for flyer in &mut self.flyers {
            let elapsed = clock - flyer.start - flyer.delay;
            if flyer.leaving {
                let gone = (elapsed / FADE).clamp(0., 1.);
                flyer.at = flyer.from.towards(flyer.from.faded(), gone);
                continue;
            }
            if let Some(spot) = spots.iter().find(|spot| spot.key == flyer.key) {
                let flown = ease_out_expo((elapsed / FLIGHT).clamp(0., 1.));
                flyer.at = flyer.from.towards(spot.place, flown);
            }
        }
        self.flyers
            .retain(|flyer| !flyer.leaving || flyer.at.shown > 0.);
    }

    /// Whether any cover is on its way or waits for its picture.
    pub fn moving(&self) -> bool {
        self.flyers.iter().any(|flyer| {
            flyer.leaving || flyer.revealed < 1. || self.clock - flyer.start - flyer.delay < FLIGHT
        })
    }

    /// The covers where they are now. `large` names a bigger copy of a cover drawn large.
    pub fn draw(
        &mut self,
        step: f32,
        large: impl Fn(&str) -> Option<SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<AnyElement> {
        let radius = Artwork::rounding(cx);
        let clock = self.clock;
        let ground = cx.theme().background;
        self.flyers
            .iter_mut()
            .map(|flyer| {
                let url = SharedString::from(flyer.key.cover.clone());
                let ready = Artwork::decoded(&url, px(SAMPLE), window, cx);
                if ready || clock - flyer.since > PATIENCE {
                    flyer.revealed = (flyer.revealed + step / REVEAL).min(1.);
                }
                let Place {
                    x, y, side, shown, ..
                } = flyer.at;
                let bigger = (side > LARGE_FROM).then(|| {
                    let url = large(&flyer.key.cover).unwrap_or_else(|| url.clone());
                    div().absolute().top_0().left_0().child(
                        Artwork::new(Some(url))
                            .size(px(side))
                            .sampled_at(px(LARGE_SAMPLE))
                            .corner_radius(radius)
                            .overlay(),
                    )
                });
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .size(px(side))
                    .rounded(radius)
                    .bg(ground)
                    .opacity(shown * flyer.revealed)
                    .child(
                        Artwork::new(Some(url))
                            .size(px(side))
                            .sampled_at(px(SAMPLE))
                            .corner_radius(radius),
                    )
                    .children(bigger)
                    .into_any_element()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(cover: &str, x: f32) -> Spot {
        Spot {
            key: Key {
                cover: Arc::from(cover),
                copy: 0,
            },
            place: Place {
                x,
                y: 0.,
                side: 100.,
                shown: 1.,
            },
            delay: 0.,
        }
    }

    fn at<'a>(flights: &'a Flights, cover: &str) -> Option<&'a Flyer> {
        flights
            .flyers
            .iter()
            .find(|flyer| &*flyer.key.cover == cover)
    }

    #[test]
    fn a_cover_both_slides_show_flies_and_the_rest_fade() {
        let mut flights = Flights::default();
        let first = [spot("stays", 0.), spot("goes", 200.)];
        flights.send(&first);
        flights.advance(&first, 5.);
        assert_eq!(at(&flights, "stays").unwrap().at.x, 0.);

        let second = [spot("stays", 400.), spot("new", 600.)];
        flights.send(&second);
        flights.advance(&second, 0.1);
        let flying = at(&flights, "stays").unwrap().at;
        assert!(flying.x > 0. && flying.x < 400. && flying.shown == 1.);
        assert!(at(&flights, "goes").unwrap().at.shown < 1.);
        assert!(at(&flights, "new").unwrap().at.shown > 0.);

        flights.advance(&second, 5.);
        assert!(at(&flights, "goes").is_none());
        assert_eq!(at(&flights, "stays").unwrap().at.x, 400.);
    }

    #[test]
    fn a_cover_turned_in_flight_starts_from_where_it_is() {
        let mut flights = Flights::default();
        let (left, right) = ([spot("a", 0.)], [spot("a", 1000.)]);
        flights.send(&left);
        flights.advance(&left, 5.);
        flights.send(&right);
        flights.advance(&right, 0.2);
        let turned = at(&flights, "a").unwrap().at.x;
        flights.send(&left);
        flights.advance(&left, 0.);
        assert_eq!(at(&flights, "a").unwrap().at.x, turned);
    }
}
