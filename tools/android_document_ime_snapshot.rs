//! Bounded, read-only IME observations for the Linux-hosted Android share probe.
use std::{process::Command, thread::sleep, time::Duration};

// Android's mksh supports pipefail. Keep timeout diagnostics, consume the dump
// to EOF, and print the completion record only if both producer and grep exit 0.
const READ: &str = "set -o pipefail && dumpsys -t 12 input_method | grep -E '^[[:space:]]*mInputShown=|DUMP TIMEOUT|DUMP SKIPPED|Permission Denial' && echo TENRATE_IME_END";

// The fallback does not run a downstream command on the device. Even in
// retry mode demand a complete new dump; keep the raw dump out of CI logs.
const READ_FULL: &str = "dumpsys -t 25 input_method && printf '\\nTENRATE_IME_END\\n'";

fn parse_full(s: &str) -> Result<bool, String> {
    let mut records = s.lines().map(str::trim).filter(|line| !line.is_empty()).peekable();
    let mut field = None;
    while let Some(line) = records.next() {
        if line.contains("DUMP TIMEOUT") || line.contains("DUMP SKIPPED")
            || line.contains("Permission Denial") || line.contains("Failed to write") {
            break;
        }
        if line == "TENRATE_IME_END" {
            if records.peek().is_none() {
                return field.ok_or_else(|| "missing current IME observation".into());
            }
            break;
        }
        if let Some(value) = line.strip_prefix("mInputShown=") {
            if field.is_some() { break; }
            field = match value {
                "true" => Some(true),
                "false" => Some(false),
                _ => break,
            };
        }
    }
    Err("incomplete, malformed or ambiguous current IME observation".into())
}

fn parse(s: &str) -> Result<bool, String> {
    let mut lines = s.lines().map(str::trim);
    match (lines.next(), lines.next(), lines.next()) {
        (Some("mInputShown=true"), Some("TENRATE_IME_END"), None) => Ok(true),
        (Some("mInputShown=false"), Some("TENRATE_IME_END"), None) => Ok(false),
        _ => Err("incomplete, malformed or ambiguous current IME observation".into()),
    }
}

fn sample(full: bool) -> Result<String, String> {
    // wait-for-device and the query share a single hard cap. In CI the adb
    // target was pinned at scenario start. No remote files or previous results.
    let serial = std::env::var("ANDROID_SERIAL").map_err(|_| "Missing pinned adb serial")?;
    let (cap, script) = if full { ("35s", READ_FULL) } else { ("20s", READ) };
    let out = Command::new("timeout").args(["-k", "2s", cap, "adb", "-s", serial.as_str(),
        "wait-for-device", "shell", script]).output().map_err(|e| e.to_string())?;
    if !out.status.success() || !out.stderr.is_empty() {
        return Err(format!("IME snapshot status={} stderr={} stdout_bytes={}",
            out.status, String::from_utf8_lossy(&out.stderr), out.stdout.len()));
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

fn observe(mut read: impl FnMut(bool) -> Result<String,String>, mut retry: impl FnMut(u64)) -> Result<bool,String> {
    for attempt in 1..=3 {
        let full = attempt > 1;
        match read(full).and_then(|s| if full { parse_full(&s) } else { parse(&s) }) {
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
        let mut modes = Vec::new();
        assert_eq!(observe(|full| { modes.push(full); samples.next().unwrap() }, |n| retries.push(n)), Ok(false));
        assert_eq!(modes, [false, true, true]);
        assert_eq!(retries, [1,2]);
    }
    #[test]
    fn raw_dump_demands_unique_field_clean_termination_and_no_diagnostics() {
        assert_eq!(parse_full("INPUT METHOD MANAGER\n history mInputShown=false\n mInputShown=true\n\nTENRATE_IME_END\n"), Ok(true));
        for invalid in [
            "mInputShown=true",
            "mInputShown=true\nmInputShown=true\nTENRATE_IME_END",
            "mInputShown=false\n*** DUMP TIMEOUT ***\nTENRATE_IME_END",
            "mInputShown=true\nTENRATE_IME_END\nlate output",
            "mInputShown=unknown\nTENRATE_IME_END",
        ] { assert!(parse_full(invalid).is_err(), "{invalid:?}"); }
    }
    #[test]
    fn persistent_failure_is_not_hidden_or_shown() {
        let mut n = 0;
        assert!(observe(|_| { n += 1; Err("offline".into()) }, |_| {}).is_err());
        assert_eq!(n, 3);
    }
}
