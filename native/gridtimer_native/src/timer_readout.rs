//! Native clock labels drawn by the compact and long Android timer readouts.
//! The Java string still belongs to the JVM; formatting needs no temporary heap string.
use std::io::Write;

// An i64 millisecond timestamp fits at most 13 decimal hour digits. The
// longest long label appends "h 59m"; the compact label uses days plus "天".
pub(super) type ClockBuffer = [u8; 24];

fn pair(n: u8) -> [u8; 2] {
    [b'0' + n / 10, b'0' + n % 10]
}

pub(super) fn format_long_duration(millis: i64, buf: &mut ClockBuffer) -> &str {
    format_clock::<false>(millis, buf)
}

pub(super) fn format_compact_timer_duration(millis: i64, buf: &mut ClockBuffer) -> &str {
    format_clock::<true>(millis, buf)
}

fn format_clock<const COMPACT: bool>(millis: i64, buf: &mut ClockBuffer) -> &str {
    let total = millis.max(0) as u64 / 1_000;
    let h = total / 3_600;
    let m = (total / 60 % 60) as u8;
    let s = (total % 60) as u8;
    let size = if h < 100 {
        let (a, b) = if COMPACT && h == 0 {
            (m, s)
        } else {
            (h as u8, m)
        };
        buf[..2].copy_from_slice(&pair(a));
        buf[2] = b':';
        buf[3..5].copy_from_slice(&pair(b));
        if COMPACT {
            5
        } else {
            buf[5] = b':';
            buf[6..8].copy_from_slice(&pair(s));
            8
        }
    } else {
        let mut rest = &mut buf[..];
        if COMPACT {
            write!(rest, "{}天", h / 24)
        } else {
            write!(rest, "{h}h {m:02}m")
        }
        .expect("every i64 duration fits ClockBuffer");
        let remaining = rest.len();
        buf.len() - remaining
    };
    std::str::from_utf8(&buf[..size]).expect("clock text is ASCII digits/punctuation or 天")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(ms: i64) {
        let total = (ms / 1_000).max(0);
        let (h, m, s) = (total / 3_600, total % 3_600 / 60, total % 60);
        let long = if h >= 100 {
            format!("{h}h {m:02}m")
        } else {
            format!("{h:02}:{m:02}:{s:02}")
        };
        let compact = if h >= 100 {
            format!("{}天", h / 24)
        } else if h > 0 {
            format!("{h:02}:{m:02}")
        } else {
            format!("{m:02}:{s:02}")
        };
        // Reuse the same dirty buffer: a shorter label must not retain an old suffix.
        let mut buf = [0xff; 24];
        assert_eq!(format_long_duration(ms, &mut buf), long);
        assert_eq!(format_compact_timer_duration(ms, &mut buf), compact);
    }

    #[test]
    fn exact_clock_labels_through_every_two_digit_second() {
        for sec in 0..=100 * 3_600 {
            check(sec * 1_000 + 999);
        }
    }

    #[test]
    fn transitions_negative_and_maximum_millis_match_the_previous_formatter() {
        for ms in [
            i64::MIN,
            -1_000,
            -999,
            -1,
            0,
            1,
            999,
            1_000,
            59_999,
            60_000,
            3_599_999,
            3_600_000,
            359_999_999,
            360_000_000,
            432_000_000,
            i64::MAX,
        ] {
            check(ms);
        }
        let mut state = 1u64;
        for _ in 0..8192 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            check(state as i64);
        }
    }
}
