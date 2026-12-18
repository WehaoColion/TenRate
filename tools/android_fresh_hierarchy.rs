// v3.0.2.81 - Collect fresh hierarchy with one checked device shell round trip.
// v3.0.2.45 - Shared fail-closed Android accessibility evidence.
use std::{thread::sleep, time::Duration};

/// A failed read-only observation is retryable; an old XML file is never
/// evidence of the current screen. Do not retry taps or keyboard events here.
pub fn fresh_hierarchy(
    command: impl FnMut(&[&str]) -> Result<String, String>,
    path: &str,
    attempts: usize,
) -> Result<String, String> {
    fresh_hierarchy_while(command, path, attempts, |_| true)
}

/// Preserve the retry rules for ordinary read-only failures, but allow callers
/// with a bounded host transport to stop at a terminal command deadline.
pub fn fresh_hierarchy_while(
    mut command: impl FnMut(&[&str]) -> Result<String, String>,
    path: &str,
    attempts: usize,
    retry: impl Fn(&str) -> bool,
) -> Result<String, String> {
    // These are controlled absolute probe paths, never shell expressions.
    if !path.starts_with('/') || !path.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-')) {
        return Err("Invalid Android hierarchy probe path".into());
    }
    // One device shell round trip rather than three ADB process launches.
    // Deletion and dump must both succeed before cat can read the new XML.
    let script = format!("rm -f {path} && uiautomator dump {path} >/dev/null && cat {path}");
    let mut last_error = String::from("No hierarchy attempts");
    for attempt in 0..attempts {
        let result = (|| {
            let xml = command(&["shell", &script])?;
            if !xml.contains("<hierarchy") || !xml.contains("</hierarchy>") {
                return Err("Incomplete Android accessibility hierarchy".to_owned());
            }
            Ok(xml)
        })();
        match result {
            Ok(xml) => return Ok(xml),
            Err(error) if !retry(&error) => return Err(error),
            Err(error) => last_error = error,
        }
        if attempt + 1 < attempts { sleep(Duration::from_millis(550)); }
    }
    Err(format!("Fresh Android accessibility hierarchy unavailable: {last_error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_dump_cannot_reuse_previous_screen() {
        let result = fresh_hierarchy(|args| {
            assert_eq!(args, ["shell", "rm -f /sdcard/probe.xml && uiautomator dump /sdcard/probe.xml >/dev/null && cat /sdcard/probe.xml"]);
            Err("simulated real dump failure".into())
        }, "/sdcard/probe.xml", 1);
        assert!(result.is_err());
        assert!(fresh_hierarchy(|_| panic!("unsafe path must not run a command"), "/sdcard/a;cat", 1).is_err());
    }

    #[test]
    fn successful_dump_requires_complete_new_hierarchy() {
        let mut calls = 0;
        let result = fresh_hierarchy(|args| {
            calls += 1;
            assert_eq!(args, ["shell", "rm -f /sdcard/probe.xml && uiautomator dump /sdcard/probe.xml >/dev/null && cat /sdcard/probe.xml"]);
            Ok("<hierarchy><node text=\"new heading\"/></hierarchy>".into())
        }, "/sdcard/probe.xml", 1).unwrap();
        assert_eq!(calls, 1);
        assert!(result.contains("new heading"));
        assert!(fresh_hierarchy(|_| Ok("<hierarchy>".into()), "/sdcard/probe.xml", 1).is_err());
    }

    #[test]
    fn terminal_transport_error_does_not_retry_a_fresh_observation() {
        let mut calls = 0;
        let result = fresh_hierarchy_while(|_| {
            calls += 1;
            Err("terminal adb deadline".into())
        }, "/sdcard/probe.xml", 5, |error| error != "terminal adb deadline");
        assert_eq!(result.unwrap_err(), "terminal adb deadline");
        assert_eq!(calls, 1);
    }
}
