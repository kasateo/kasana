//! Draws the picture a recap ends with, for saving and sending: the covers of the period over
//! its name, the time listened, and the artists and songs on top. It is laid out in its own
//! fixed size, whatever window it is made from.

use std::fmt::Write as _;
use std::io::Cursor;
use std::sync::Arc;

use anyhow::{Context as _, Result};
use gpui::{App, Hsla, Rgba};
use i18n::t;
use image::imageops::FilterType;
use image::{ImageFormat, RgbaImage};
use logic::recap::Recap;
use resvg::tiny_skia::{IntSize, Pixmap, Transform};
use resvg::usvg::fontdb::{Database, Source};
use resvg::usvg::{Options, Tree};
use ui::CoverPalette;

use super::period_name;

const WIDTH: u32 = 1080;
const HEIGHT: u32 = 1350;
/// The side of the leading cover. Two smaller ones stand beside it and fill the width.
const LEAD: u32 = 720;
const MARGIN: f32 = 56.;
/// The right edge of the text.
const EDGE: f32 = WIDTH as f32 - MARGIN;
/// Where the second column of names starts, and how wide a column is.
const COLUMN: f32 = 560.;
const COLUMN_WIDTH: f32 = 464.;
/// How far a name stands from its place.
const PLACE: f32 = 40.;
/// How many names each list holds.
const NAMES: usize = 5;

const GROUND: image::Rgba<u8> = image::Rgba([11, 11, 13, 255]);
const TEXT: &str = "#f5f5f6";
const MUTED: &str = "#8e8e95";
const LINE: &str = "#26262a";

/// The faces the picture is set in. Letters none of them hold come from the system's fonts.
const FACES: [&str; 6] = [
    "fonts/Inter-Bold.ttf",
    "fonts/Inter-SemiBold.ttf",
    "fonts/Inter-Medium.ttf",
    "fonts/KasanaHangul.ttf",
    "fonts/Vazirmatn-Bold.ttf",
    "fonts/Vazirmatn-Medium.ttf",
];

/// The font files the picture is set in, read from the app's own assets.
pub(super) struct Fonts(Vec<Arc<dyn AsRef<[u8]> + Send + Sync>>);

impl Fonts {
    pub(super) fn load(cx: &App) -> Self {
        let assets = cx.asset_source();
        let faces = FACES
            .iter()
            .filter_map(|face| assets.load(face).ok().flatten())
            .map(|bytes| Arc::new(bytes) as Arc<dyn AsRef<[u8]> + Send + Sync>)
            .collect();
        Self(faces)
    }
}

/// The covers the picture shows with the provider each is from: the leading artist's first,
/// then the top songs'.
pub(super) fn covers(recap: &Recap) -> Vec<(Arc<str>, Arc<str>)> {
    let lead = recap
        .artists
        .first()
        .and_then(|artist| Some((artist.provider.clone(), artist.cover.clone()?)));
    let songs = recap
        .songs
        .iter()
        .filter_map(|song| Some((song.provider.clone(), song.track.cover.clone()?)));
    let mut covers: Vec<(Arc<str>, Arc<str>)> = Vec::new();
    for (provider, cover) in lead.into_iter().chain(songs) {
        if covers.len() == 3 {
            break;
        }
        if covers.iter().all(|(_, held)| *held != cover) {
            covers.push((provider, cover));
        }
    }
    covers
}

/// Draws the picture of `recap` and returns it as a PNG file. `covers` are image files in the
/// order [`covers`] names them; one that does not decode is left out.
pub(super) fn draw(
    recap: &Recap,
    covers: Vec<Vec<u8>>,
    palette: CoverPalette,
    fonts: Fonts,
) -> Result<Vec<u8>> {
    let mut canvas = RgbaImage::from_pixel(WIDTH, HEIGHT, GROUND);
    let shown = lay_covers(&mut canvas, &covers);
    let accent = accent(palette);
    let pen = Pen::new(fonts, recap);
    let sheet = pen.sheet(recap, &accent, shown);
    let tree = Tree::from_str(&sheet, &pen.options).context("cannot lay the picture out")?;
    let size = IntSize::from_wh(WIDTH, HEIGHT).context("cannot size the picture")?;
    let mut pixmap =
        Pixmap::from_vec(canvas.into_raw(), size).context("cannot start the picture")?;
    resvg::render(&tree, Transform::identity(), &mut pixmap.as_mut());
    // every pixel is opaque, so the premultiplied colours are the plain ones
    let drawn = RgbaImage::from_raw(WIDTH, HEIGHT, pixmap.take())
        .context("cannot read the picture back")?;
    let mut file = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(drawn)
        .into_rgb8()
        .write_to(&mut file, ImageFormat::Png)
        .context("cannot encode the picture")?;
    Ok(file.into_inner())
}

/// Lays the covers over the top of the picture, edge to edge, and says whether any was there.
fn lay_covers(canvas: &mut RgbaImage, covers: &[Vec<u8>]) -> bool {
    let decoded: Vec<_> = covers
        .iter()
        .filter_map(|cover| image::load_from_memory(cover).ok())
        .collect();
    let beside = WIDTH - LEAD;
    let slots: &[(u32, u32, u32, u32)] = match decoded.len() {
        0 => return false,
        1 => &[(0, 0, WIDTH, LEAD)],
        2 => &[(0, 0, LEAD, LEAD), (LEAD, 0, beside, LEAD)],
        _ => &[
            (0, 0, LEAD, LEAD),
            (LEAD, 0, beside, LEAD / 2),
            (LEAD, LEAD / 2, beside, LEAD / 2),
        ],
    };
    for (cover, (x, y, width, height)) in decoded.iter().zip(slots) {
        let cover = cover
            .resize_to_fill(*width, *height, FilterType::CatmullRom)
            .into_rgba8();
        image::imageops::overlay(canvas, &cover, i64::from(*x), i64::from(*y));
    }
    true
}

/// The colour of the leading cover as a flat accent that reads on the dark ground.
fn accent(palette: CoverPalette) -> String {
    let Some(colour) = palette.primary else {
        return TEXT.to_owned();
    };
    let colour = Rgba::from(Hsla {
        s: colour.s.clamp(0.45, 0.95),
        l: colour.l.clamp(0.58, 0.72),
        ..colour
    });
    let byte = |part: f32| (part * 255.).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        byte(colour.r),
        byte(colour.g),
        byte(colour.b)
    )
}

/// How a line of text is set.
#[derive(Clone, Copy)]
struct Style<'a> {
    size: f32,
    weight: u16,
    fill: &'a str,
    /// Whether the line ends at its position instead of starting there.
    ends: bool,
}

struct Pen {
    options: Options<'static>,
}

impl Pen {
    /// The system's fonts are read only when a name needs one, since looking through them takes
    /// a moment.
    fn new(fonts: Fonts, recap: &Recap) -> Self {
        let mut database = Database::new();
        for face in fonts.0 {
            database.load_font_source(Source::Binary(face));
        }
        let names = recap
            .artists
            .iter()
            .take(NAMES)
            .map(|artist| artist.name.as_str())
            .chain(
                recap
                    .songs
                    .iter()
                    .take(NAMES)
                    .map(|song| song.track.name.as_str()),
            );
        if names.flat_map(str::chars).any(foreign) || foreign_words() {
            database.load_system_fonts();
        }
        Self {
            options: Options {
                font_family: "Inter".to_owned(),
                fontdb: Arc::new(database),
                ..Options::default()
            },
        }
    }

    fn sheet(&self, recap: &Recap, accent: &str, covered: bool) -> String {
        let mut sheet = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}">"#
        );
        if !covered {
            bars(&mut sheet, 330., 150., 6.6, 34., accent);
        }

        let minutes = recap.time.as_secs() / 60;
        let total = grouped(minutes);
        let unit = t!("recap-minutes-unit", count = minutes);
        let number = Style {
            size: 88.,
            weight: 700,
            fill: TEXT,
            ends: true,
        };
        let label = Style {
            size: 28.,
            weight: 500,
            fill: MUTED,
            ends: true,
        };
        let baseline = 930.;
        let taken = self.width(&total, number).max(self.width(&unit, label));
        let name = period_name(recap.period);
        let title = Style {
            size: 214.,
            weight: 700,
            fill: accent,
            ends: false,
        };
        let title = self.fitted(&name, title, EDGE - MARGIN - taken - 40.);
        // the digits of the year start right at the margin, past the air Inter leaves before them
        self.line(
            &mut sheet,
            &name,
            MARGIN - title.size * 0.045,
            baseline,
            title,
        );
        self.line(&mut sheet, &unit, EDGE, baseline - 88., label);
        self.line(&mut sheet, &total, EDGE, baseline, number);
        rule(&mut sheet, 978.);

        let artists = recap.artists.iter().map(|artist| artist.name.clone());
        let songs = recap.songs.iter().map(|song| song.track.name.clone());
        self.list(
            &mut sheet,
            MARGIN,
            &t!("recap-artists"),
            artists.take(NAMES).collect(),
            accent,
        );
        self.list(
            &mut sheet,
            COLUMN,
            &t!("recap-songs"),
            songs.take(NAMES).collect(),
            accent,
        );

        rule(&mut sheet, 1286.);
        bars(&mut sheet, MARGIN, 1304., 0.5, 2.4, TEXT);
        let brand = Style {
            size: 24.,
            weight: 600,
            fill: TEXT,
            ends: false,
        };
        self.line(&mut sheet, "Kasana", MARGIN + 42., 1327., brand);
        let note = Style {
            size: 24.,
            weight: 500,
            fill: MUTED,
            ends: true,
        };
        let mut notes = notes(recap);
        while self.width(&notes.join(SEPARATOR), note) > EDGE - MARGIN - 200. {
            notes.pop();
        }
        self.line(&mut sheet, &notes.join(SEPARATOR), EDGE, 1327., note);
        sheet.push_str("</svg>");
        sheet
    }

    fn list(&self, sheet: &mut String, x: f32, title: &str, names: Vec<String>, accent: &str) {
        let heading = Style {
            size: 26.,
            weight: 500,
            fill: MUTED,
            ends: false,
        };
        self.line(sheet, title, x, 1026., heading);
        for (index, name) in names.iter().enumerate() {
            let baseline = 1076. + index as f32 * 44.;
            let place = Style {
                size: 30.,
                weight: 600,
                fill: accent,
                ends: false,
            };
            let style = Style {
                fill: TEXT,
                ..place
            };
            self.line(sheet, &(index + 1).to_string(), x, baseline, place);
            let name = self.clipped(name, style, COLUMN_WIDTH - PLACE);
            self.line(sheet, &name, x + PLACE, baseline, style);
        }
    }

    fn line(&self, sheet: &mut String, text: &str, x: f32, baseline: f32, style: Style) {
        let Style {
            size, weight, fill, ..
        } = style;
        let anchor = match style.ends {
            true => "end",
            false => "start",
        };
        let spacing = tracking(size);
        let text = escaped(text);
        let _ = write!(
            sheet,
            r#"<text x="{x}" y="{baseline}" font-size="{size}" font-weight="{weight}" fill="{fill}" text-anchor="{anchor}" letter-spacing="{spacing}">{text}</text>"#
        );
    }

    /// How wide a line comes out, measured the way it is drawn.
    fn width(&self, text: &str, style: Style) -> f32 {
        if text.trim().is_empty() {
            return 0.;
        }
        let mut sheet =
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="4000" height="400">"#.to_owned();
        self.line(
            &mut sheet,
            text,
            0.,
            200.,
            Style {
                ends: false,
                ..style
            },
        );
        sheet.push_str("</svg>");
        Tree::from_str(&sheet, &self.options)
            .map_or(0., |tree| tree.root().abs_bounding_box().width())
    }

    /// `style` made smaller until `text` fits into `room`.
    fn fitted<'a>(&self, text: &str, style: Style<'a>, room: f32) -> Style<'a> {
        let width = self.width(text, style);
        match width > room {
            true => Style {
                size: style.size * room / width,
                ..style
            },
            false => style,
        }
    }

    /// `text` cut to fit into `room`, with an ellipsis once anything is gone.
    fn clipped(&self, text: &str, style: Style, room: f32) -> String {
        if self.width(text, style) <= room {
            return text.to_owned();
        }
        let letters: Vec<char> = text.chars().collect();
        let cut = |kept: usize| {
            let kept: String = letters[..kept].iter().collect();
            format!("{}…", kept.trim_end())
        };
        let (mut fits, mut over) = (0, letters.len());
        while over - fits > 1 {
            let middle = (fits + over) / 2;
            match self.width(&cut(middle), style) <= room {
                true => fits = middle,
                false => over = middle,
            }
        }
        cut(fits)
    }
}

const SEPARATOR: &str = "  ·  ";

/// The few words at the foot: the longest streak and how many artists were new.
fn notes(recap: &Recap) -> Vec<String> {
    let streak = recap
        .streak
        .map(|streak| t!("recap-card-streak", count = streak.days).to_string());
    let new = recap
        .discoveries
        .as_ref()
        .map(|new| t!("recap-card-new", count = new.count).to_string());
    streak.into_iter().chain(new).collect()
}

/// The five bars of the app's icon.
fn bars(sheet: &mut String, x: f32, y: f32, scale: f32, stroke: f32, fill: &str) {
    let _ = write!(
        sheet,
        r#"<g fill="none" stroke="{fill}" stroke-width="{}" stroke-linecap="round" transform="translate({x} {y}) scale({scale})">"#,
        stroke / scale
    );
    for (at, top, foot) in [
        (4., 22., 38.),
        (18., 12., 48.),
        (32., 2., 58.),
        (46., 12., 48.),
        (60., 22., 38.),
    ] {
        let _ = write!(sheet, r#"<path d="M{at} {top}V{foot}"/>"#);
    }
    sheet.push_str("</g>");
}

fn rule(sheet: &mut String, y: f32) {
    let width = EDGE - MARGIN;
    let _ = write!(
        sheet,
        r#"<rect x="{MARGIN}" y="{y}" width="{width}" height="2" fill="{LINE}"/>"#
    );
}

/// Big type is set tighter, the way the app sets its own titles.
fn tracking(size: f32) -> f32 {
    match size > 60. {
        true => -size * 0.03,
        false => 0.,
    }
}

/// `text` as the content of an XML element, without the control characters XML forbids.
fn escaped(text: &str) -> String {
    let mut safe = String::with_capacity(text.len());
    for letter in text.chars().filter(|letter| !letter.is_control()) {
        match letter {
            '&' => safe.push_str("&amp;"),
            '<' => safe.push_str("&lt;"),
            '>' => safe.push_str("&gt;"),
            _ => safe.push(letter),
        }
    }
    safe
}

/// Whether a letter lies outside of what the app's own Latin and Cyrillic faces hold.
fn foreign(letter: char) -> bool {
    !matches!(letter, '\0'..='\u{052F}' | '\u{1E00}'..='\u{1FFF}' | '\u{2000}'..='\u{206F}')
}

/// Whether the words of the active language need letters the app's own faces do not hold.
fn foreign_words() -> bool {
    [t!("recap-artists"), t!("recap-songs")]
        .iter()
        .any(|word| word.chars().any(foreign))
}

/// A count with its thousands set apart the way the active language does.
fn grouped(value: u64) -> String {
    let group = t!("number-group");
    let digits = value.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push_str(&group);
        }
        grouped.push(digit);
    }
    grouped
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::time::Duration;

    use jiff::civil::date;
    use jiff::tz::TimeZone;
    use logic::recap::{Period, Play};
    use music::Track;

    use super::*;

    fn fonts() -> Fonts {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets");
        let faces = FACES
            .iter()
            .map(|face| std::fs::read(format!("{folder}/{face}")).unwrap())
            .map(|bytes| Arc::new(bytes) as Arc<dyn AsRef<[u8]> + Send + Sync>)
            .collect();
        Fonts(faces)
    }

    fn recap(names: &[(&str, &str)]) -> Recap {
        let start = date(2026, 3, 1)
            .to_zoned_datetime(TimeZone::UTC)
            .unwrap()
            .timestamp()
            .as_millisecond();
        let plays = (0..240)
            .map(|index| {
                let (name, artist) = names[index * index % names.len()];
                Play {
                    track: Track {
                        name: name.to_owned(),
                        artists: Arc::from(artist),
                        duration: Duration::from_secs(200),
                        ..Track::default()
                    },
                    provider: Arc::from("local"),
                    at: start + index as i64 * 6 * 3_600_000,
                    heard: Some(Duration::from_secs(200)),
                }
            })
            .collect();
        Recap::of(
            Period::Year(2026),
            plays,
            &HashSet::new(),
            Some(start),
            &TimeZone::UTC,
        )
    }

    fn cover(colour: [u8; 3]) -> Vec<u8> {
        let mut file = Cursor::new(Vec::new());
        image::RgbImage::from_pixel(64, 64, image::Rgb(colour))
            .write_to(&mut file, ImageFormat::Png)
            .unwrap();
        file.into_inner()
    }

    #[test]
    fn the_picture_holds_the_covers_and_the_text() {
        let recap = recap(&[("One <song> & \"more\"", "Someone"), ("Two\u{1}", "Else")]);
        let covers = vec![
            cover([200, 40, 40]),
            cover([40, 200, 40]),
            b"broken".to_vec(),
        ];
        let file = draw(&recap, covers, CoverPalette::default(), fonts()).unwrap();
        let drawn = image::load_from_memory(&file).unwrap().into_rgb8();
        assert_eq!(drawn.dimensions(), (WIDTH, HEIGHT));
        assert_eq!(drawn.get_pixel(20, 20).0, [200, 40, 40]);
        assert_eq!(drawn.get_pixel(WIDTH - 20, 20).0, [40, 200, 40]);
        let light = drawn
            .enumerate_pixels()
            .filter(|(_, y, pixel)| *y > LEAD && pixel.0[0] > 200)
            .count();
        assert!(light > 5_000, "the text is missing: {light} light pixels");
    }

    #[test]
    fn a_long_name_is_cut_and_a_long_title_shrinks() {
        let recap = recap(&[("One", "Someone")]);
        let pen = Pen::new(fonts(), &recap);
        let style = Style {
            size: 30.,
            weight: 600,
            fill: TEXT,
            ends: false,
        };
        let long = "A name that goes on and on and does not stop for anything at all";
        let cut = pen.clipped(long, style, 300.);
        assert!(cut.ends_with('…') && cut.len() > 10);
        assert!(pen.width(&cut, style) <= 300.);
        assert_eq!(pen.clipped("Short", style, 300.), "Short");
        let fitted = pen.fitted(long, style, 300.);
        assert!((pen.width(long, fitted) - 300.).abs() < 6.);
    }

    /// Writes the picture to look at when `RECAP_PICTURE` names a file.
    #[test]
    fn a_picture_to_look_at() {
        let Ok(path) = std::env::var("RECAP_PICTURE") else {
            return;
        };
        let folder = std::env::var("RECAP_COVERS").unwrap_or_default();
        let covers = (0..3)
            .filter_map(|index| std::fs::read(format!("{folder}/{index:02}.jpg")).ok())
            .collect();
        let recap = recap(&[
            ("Мой старый двор", "Тихий Час"),
            ("Wildfire Season", "Tidal Room"),
            ("Соседи сверху", "Дни Недели"),
            (
                "Halfway Home to Somewhere We Have Never Been",
                "June & the Static",
            ),
            ("夜に駆ける", "YOASOBI"),
            ("Крыши", "Нулевой Этаж"),
        ]);
        let palette = CoverPalette {
            primary: Some(gpui::hsla(0.07, 0.9, 0.55, 1.)),
            ..CoverPalette::default()
        };
        std::fs::write(path, draw(&recap, covers, palette, fonts()).unwrap()).unwrap();
    }
}
