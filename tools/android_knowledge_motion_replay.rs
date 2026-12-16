//! Replay the exact unrecorded folder-motion sequence in the gate and diagnostics.
use std::time::Duration;
#[path = "android_ime_marker.rs"]
mod android_ime_marker;
pub(crate) use android_ime_marker::ImeStableMarker;

// The post-gate diagnostic reopens the very same folder as the scored probe.
pub(crate) const FOLDER: &str = ImeStableMarker::new("531749286035127460892").as_str();

pub fn replay(
    x: &str, y: &str,
    mut command: impl FnMut(&[&str]) -> Result<(), String>,
    mut settle: impl FnMut(Duration),
) -> Result<(), String> {
    const SETTLE: Duration = Duration::from_millis(900);
    for _ in 0..6 {
        command(&["shell", "input", "tap", x, y])?;
        settle(SETTLE);
        command(&["shell", "input", "keyevent", "4"])?;
        settle(SETTLE);
    }
    command(&["shell", "input", "tap", x, y])?;
    settle(SETTLE);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_gate_order_and_delay_are_shared() {
        let mut calls = Vec::new();
        let mut delays = Vec::new();
        replay("81", "99", |args| { calls.push(args.join(" ")); Ok(()) }, |d| delays.push(d)).unwrap();
        assert_eq!(calls.len(), 13);
        assert!(calls.iter().enumerate().all(|(i, x)| x ==
            if i % 2 == 0 { "shell input tap 81 99" } else { "shell input keyevent 4" }));
        assert_eq!(delays, [Duration::from_millis(900); 13]);
    }
}
