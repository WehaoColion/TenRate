//! Bounded, read-only IME observations for the Linux-hosted Android share probe.
use std::{process::Command, thread::sleep, time::Duration};

// Android's mksh supports pipefail. Keep timeout diagnostics, consume the dump
// to EOF, and print the completion record only if both producer and grep exit 0.
const READ: &str = "set -o pipefail && dumpsys -t 12 input_method | grep -E '^[[:space:]]*mInputShown=|DUMP TIMEOUT|DUMP SKIPPED|Permission Denial' && echo TENRATE_IME_END";

fn parse(s: &str) -> Result<bool, String> {
    let mut lines = s.lines().map(str::trim);
    match (lines.next(), lines.next(), lines.next()) {
        (Some("mInputShown=true"), Some("TENRATE_IME_END"), None) => Ok(true),
        (Some("mInputShown=false"), Some("TENRATE_IME_END"), None) => Ok(false),
        _ => Err("incomplete, malformed or ambiguous current IME observation".into()),
    }
}

fn sample() -> Result<String, String> {
    // wait-for-device and the query share a single hard cap. In CI the adb
    // target was pinned at scenario start. No remote files or previous results.
    let serial = std::env::var("ANDROID_SERIAL").map_err(|_| "Missing pinned adb serial")?;
    let out = Command::new("timeout").args(["-k", "2s", "20s", "adb", "-s", serial.as_str(),
        "wait-for-device", "shell", READ]).output().map_err(|e| e.to_string())?;
    if !out.status.success() || !out.stderr.is_empty() {
        return Err(format!("IME snapshot status={} stderr={} stdout_bytes={}",
            out.status, String::from_utf8_lossy(&out.stderr), out.stdout.len()));
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

fn observe(mut read: impl FnMut() -> Result<String,String>, mut retry: impl FnMut(u64)) -> Result<bool,String> {
    for attempt in 1..=3 {
        match read().and_then(|s| parse(&s)) {
            Ok(shown) => return Ok(shown),
            Err(e) if attempt == 3 => return Err(e),
            Err(e) => { eprintln!("Read-only IME observation {attempt}/3: {e}"); retry(attempt); }
        }
    }
    unreachable!()
}

pub(super) fn shown() -> Result<bool,String> {
    observe(sample, |attempt| sleep(Duration::from_millis(500 * attempt)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresh_unambiguous_current_field_required() {
        assert_eq!(parse("     mInputShown=true\r\nTENRATE_IME_END\r\n"), Ok(true));
        assert_eq!(parse("mInputShown=false\nTENRATE_IME_END\n"), Ok(false));
        for s in ["", "mInputShown=true", "history: mInputShown=true\nTENRATE_IME_END",
            "mInputShown=true?\nTENRATE_IME_END", "mInputShown=false\nmInputShown=true\nTENRATE_IME_END",
            "mInputShown=true\nmInputShown=true\nTENRATE_IME_END", "mInputShown=true\nDUMP TIMEOUT\nTENRATE_IME_END",
            "TENRATE_IME_END", "mInputShown=true\nTENRATE_IME_END\nextra"] {
            assert!(parse(s).is_err(), "{s:?}");
        }
    }
    #[test]
    fn transient_failure_requires_one_new_complete_sample() {
        let mut samples = [Err("transport 255".into()), Ok("mInputShown=true".into()),
            Ok("mInputShown=false\nTENRATE_IME_END\n".into())].into_iter();
        let mut retries = Vec::new();
        assert_eq!(observe(|| samples.next().unwrap(), |n| retries.push(n)), Ok(false));
        assert_eq!(retries, [1,2]);
    }
    #[test]
    fn persistent_failure_is_not_hidden_or_shown() {
        let mut n = 0;
        assert!(observe(|| { n += 1; Err("offline".into()) }, |_| {}).is_err());
        assert_eq!(n, 3);
    }
}
