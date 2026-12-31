// 3.0.3.151 - 在两批历史之间响应 Android 温控，不中断已开始的事务。
// Domain result in milliseconds. Negative values never authorize a write.
pub const PAUSE: i64 = -2;
pub const COOL: i64 = -1;
const MAX_COOLING_MS: i64 = 180_000;

// Android's PowerManager status, not a battery temperature. In particular,
// device-specific skin temperature thresholds must remain with the OS.
pub fn delay_ms(status: i32, previous_work_ms: i64, cooling_ms: i64) -> i64 {
    let cost = previous_work_ms.clamp(0, 2000);
    match status {
        0 => 0,
        1 => cost / 4,
        2 => cost.max(100),
        3 if cooling_ms < MAX_COOLING_MS => COOL,
        _ => PAUSE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_load_cannot_start_a_batch_and_cooling_is_bounded() {
        assert_eq!(delay_ms(3, 0, 0), COOL, "never write while cooling");
        assert_eq!(delay_ms(3, 500, 179_999), COOL);
        assert_eq!(delay_ms(3, 500, 180_000), PAUSE);
        for level in [4, 5, 6, 7] {
            assert_eq!(delay_ms(level, 100, 0), PAUSE, "stop at critical status");
        }
        // After cooling off, recover on the original cursor with bounded
        // pacing. Prior cooling time must not force another manual pause.
        assert_eq!(delay_ms(2, 350, 180_000), 350);
        assert_eq!(delay_ms(2, i64::MAX, 0), 2000);
        assert_eq!(delay_ms(1, 400, 0), 100);
        assert_eq!(delay_ms(0, i64::MAX, i64::MAX), 0);
    }
}
