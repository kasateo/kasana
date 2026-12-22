//! Reading and writing track times typed by hand, such as the position a jump goes to.

use std::time::Duration;

/// The position `text` names: plain seconds (`83`), minutes and seconds (`1:23`) or hours,
/// minutes and seconds (`1:02:03`). The seconds may carry a fraction (`1:23.5`). Anything else,
/// including a minutes or seconds field of 60 or more after a larger one, reads as nothing.
pub fn parse_clock(text: &str) -> Option<Duration> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() > 3 {
        return None;
    }
    let mut seconds = 0.;
    for (index, part) in parts.iter().enumerate() {
        let first = index == 0;
        let last = index == parts.len() - 1;
        let value = if last {
            let number = part.trim();
            if number.is_empty()
                || !number.chars().all(|c| c.is_ascii_digit() || c == '.')
                || number.matches('.').count() > 1
                || number.starts_with('.')
            {
                return None;
            }
            number.parse::<f64>().ok()?
        } else {
            let number = part.trim();
            if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            number.parse::<u32>().ok()? as f64
        };
        if !first && value >= 60. {
            return None;
        }
        seconds = seconds * 60. + value;
    }
    (seconds.is_finite() && seconds < 100. * 3600.).then(|| Duration::from_secs_f64(seconds))
}

/// `position` as the clock a jump field shows: `1:23`, or `1:02:03` from an hour on.
pub fn format_clock(position: Duration) -> String {
    let total = position.as_secs();
    let (hours, minutes, seconds) = (total / 3600, total / 60 % 60, total % 60);
    match hours {
        0 => format!("{minutes}:{seconds:02}"),
        _ => format!("{hours}:{minutes:02}:{seconds:02}"),
    }
}

/// The line copied for a track: `Artist - Title (Album)`, leaving out what is empty.
pub fn track_line(title: &str, artists: &str, album: &str) -> String {
    let mut line = match artists.is_empty() {
        true => title.to_owned(),
        false => format!("{artists} - {title}"),
    };
    if !album.is_empty() {
        line.push_str(&format!(" ({album})"));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(text: &str) -> Option<u64> {
        parse_clock(text).map(|d| d.as_secs())
    }

    #[test]
    fn reads_seconds_minutes_and_hours() {
        assert_eq!(secs("83"), Some(83));
        assert_eq!(secs("1:23"), Some(83));
        assert_eq!(secs(" 0:05 "), Some(5));
        assert_eq!(secs("1:02:03"), Some(3723));
        assert_eq!(parse_clock("1:23.5"), Some(Duration::from_millis(83_500)));
    }

    #[test]
    fn refuses_what_is_not_a_time() {
        for text in ["", "abc", "1:", ":30", "1:75", "1:2:3:4", "-5", "1::3", "1.5:30", ".5"] {
            assert_eq!(parse_clock(text), None, "{text:?}");
        }
    }

    #[test]
    fn formats_a_clock_back() {
        assert_eq!(format_clock(Duration::from_secs(83)), "1:23");
        assert_eq!(format_clock(Duration::from_secs(3723)), "1:02:03");
        assert_eq!(parse_clock(&format_clock(Duration::from_secs(3723))), Some(Duration::from_secs(3723)));
    }

    #[test]
    fn writes_the_track_line() {
        assert_eq!(track_line("Song", "Band", "Record"), "Band - Song (Record)");
        assert_eq!(track_line("Song", "", ""), "Song");
        assert_eq!(track_line("Song", "Band", ""), "Band - Song");
    }
}
