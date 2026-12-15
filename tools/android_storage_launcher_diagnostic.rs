//! Supplemental, read-only evidence after the storage-growth prelaunch fails.
//! It cannot change the original error, readiness loop, or measured workload.
use super::android_launcher_ready;
#[allow(dead_code)]
#[path = "android_board_adb.rs"]
mod android_board_adb;
use std::{env, fmt::Write as _, fs::OpenOptions, io::Write as _, path::Path, time::{Duration, Instant}};

const TOTAL: Duration = Duration::from_secs(12);
const GRACE: Duration = Duration::from_millis(250);
const DEVICE: &[&str] = &["devices"];
const AVD: &[&str] = &["emu", "avd", "name"];
const BOOT: &[&str] = &["shell", "cat", "/proc/sys/kernel/random/boot_id"];
const IDENTITY: &[&str] = &["shell", "getprop ro.kernel.qemu; getprop ro.boot.qemu; getprop ro.build.version.sdk; cat /proc/sys/kernel/random/boot_id"];
const EVENTS: &[&str] = &["logcat", "-d", "-b", "events", "-v", "epoch", "-s", "am_anr:I", "am_crash:I", "am_proc_start:I"];
const FOCUS: &[&str] = &["shell", "dumpsys", "window", "windows"];
const LAUNCHER: &str = "com.google.android.apps.nexuslauncher";
const APP: &str = "com.ofairyo.gridtimer";

fn hosted(get: impl Fn(&str) -> String) -> bool {
    get("GITHUB_ACTIONS") == "true" && get("RUNNER_ENVIRONMENT") == "github-hosted"
        && get("GITHUB_REPOSITORY").eq_ignore_ascii_case("WehaoColion/TenRate")
        && get("GITHUB_JOB") == "storage-growth-emulator"
}

fn selected_serial(list: &str, configured: Option<&str>) -> Option<String> {
    let mut lines = list.lines().map(str::trim).filter(|s| !s.is_empty());
    if lines.next()? != "List of devices attached" { return None; }
    let mut fields = lines.next()?.split_ascii_whitespace();
    let serial = fields.next()?;
    if !serial.strip_prefix("emulator-").is_some_and(|n| n.parse::<u16>().is_ok()) ||
        fields.next() != Some("device") || fields.next().is_some() || lines.next().is_some() ||
        configured.is_some_and(|value| value != serial) { return None; }
    Some(serial.to_owned())
}

fn boot_id(id: &str) -> bool {
    id.len() == 36 && id.bytes().enumerate().all(|(i,b)|
        if [8,13,18,23].contains(&i) { b == b'-' } else { b.is_ascii_hexdigit() })
}

fn package_events(log: &str) -> String {
    let mut details = String::new();
    for (tag, index) in [("am_anr", 2), ("am_crash", 2), ("am_proc_start", 3)] {
        for package in [APP, LAUNCHER] {
            let mut seen = 0;
            for line in log.lines() {
                let Some((header, payload)) = line.split_once('[') else { continue; };
                if !header.trim_end().strip_suffix(':').is_some_and(|prefix|
                    prefix.split_ascii_whitespace().last() == Some(tag)) { continue; }
                let Some(process) = payload.split(',').nth(index).map(str::trim) else { continue; };
                if process.split(':').next() != Some(package) { continue; }
                seen += 1;
                // Enough to correlate observers without copying crash payloads.
                if seen <= 12 {
                    let time = header.split_ascii_whitespace().next().unwrap_or("unknown");
                    let time = if time.bytes().all(|b| b.is_ascii_digit() || b == b'.') { time } else { "unknown" };
                    let pid = payload.split(',').nth(1).and_then(|s| s.trim().parse::<u32>().ok());
                    let _ = writeln!(details, "event={tag} package={package} guest_epoch={time} pid={pid:?}");
                }
            }
            let _ = writeln!(details, "seen={tag} package={package} records={seen}");
        }
    }
    details
}

fn collect_guest(
    configured: Option<&str>, mut read: impl FnMut(&[&str]) -> Result<String, String>,
) -> Result<String, String> {
    let serial = selected_serial(&read(DEVICE)?, configured).ok_or("No unique selected hosted emulator")?;
    let mut device = |args: &[&str]| {
        let mut scoped = vec!["-s", &serial];
        scoped.extend_from_slice(args);
        read(&scoped)
    };
    let name = device(AVD)?;
    if !matches!(name.trim().lines().map(str::trim).collect::<Vec<_>>().as_slice(), ["test"] | ["test", "OK"]) {
        return Err("Not the existing disposable AVD".into());
    }
    let id = device(IDENTITY)?;
    let fields = id.lines().map(str::trim).collect::<Vec<_>>();
    let [qemu, boot_qemu, api, boot] = fields.as_slice() else { return Err("Missing emulator identity fields".into()); };
    if (*qemu != "1" && *boot_qemu != "1") || !matches!(*api, "35" | "36") || !boot_id(boot) {
        return Err("Emulator build/API/boot identity unproved".into());
    }
    let events = device(EVENTS);
    let focus = device(FOCUS);
    if device(BOOT)?.trim() != *boot { return Err("Guest boot changed during diagnostics; observations withheld".into()); }
    let mut out = format!("guest_snapshot=post_failure_only\nserial={serial}\navd=test\napi={api}\nboot_id={boot}\n");
    match events {
        Ok(log) if log.lines().any(|line| line.contains("beginning of events") || line.split_once('[').is_some()) => {
            out.push_str("event_buffer=retained_events_only\n"); out.push_str(&package_events(&log));
        }
        _ => out.push_str("event_buffer=unavailable_or_empty_no_conclusion\n"),
    }
    let focus = focus.as_deref().unwrap_or_default().lines().map(str::trim)
        .filter(|line| line.starts_with("mCurrentFocus=") || line.starts_with("mFocusedApp="))
        .take(8).collect::<Vec<_>>();
    if focus.is_empty() { out.push_str("window_focus=unavailable\n"); }
    for line in focus { let _ = writeln!(out, "{}", line.chars().take(256).collect::<String>()); }
    Ok(out)
}

pub(super) fn await_home(root: &Path) -> Result<(), String> {
    if !hosted(|name| env::var(name).unwrap_or_default()) { return android_launcher_ready::await_home(root); }
    let mut waits = Vec::with_capacity(3);
    let result = android_launcher_ready::await_home_observing_wait(root, |started, finished, accepted| {
        waits.push((started.as_millis(), finished.as_millis(), accepted));
    });
    if result.is_err() {
        let mut note = String::from("classification=diagnostic_only\napp_launch_by_probe=not_reached\nwait_adb_success_is_not_input_delivery_proof=true\nwait_columns=attempt,host_start_ms,host_end_ms,adb_success\n");
        for (i, (start,end,ok)) in waits.into_iter().enumerate() {
            let _ = writeln!(note, "wait={},{start},{end},{ok}", i + 1);
        }
        let serial = env::var("ANDROID_SERIAL").ok();
        let deadline = Instant::now() + TOTAL;
        match collect_guest(serial.as_deref(), |args| {
            let limit = deadline.saturating_duration_since(Instant::now()).checked_sub(GRACE)
                .filter(|time| !time.is_zero()).ok_or("Launcher diagnostics deadline reached")?;
            let output = android_board_adb::output_with_limits("storage launcher diagnostics", args,
                limit.min(Duration::from_secs(3)), GRACE)?;
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        }) {
            Ok(snapshot) => note.push_str(&snapshot),
            Err(error) => { let _ = writeln!(note, "guest_snapshot=unavailable: {}", error.lines().next().unwrap_or("unknown")); }
        }
        if let Err(error) = OpenOptions::new().write(true).create_new(true)
            .open(root.join("storage_launcher_preflight.txt")).and_then(|mut file| file.write_all(note.as_bytes())) {
            eprintln!("Unable to record supplemental launcher diagnostics: {error}");
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;
    const SERIAL: &str = "emulator-5554";
    const SINGLE: &str = "List of devices attached\r\nemulator-5554\tdevice\r\n";
    const FIRST: &str = "aa022dbf-d22c-4409-8898-05e0d9e0c611";
    const SECOND: &str = "bb022dbf-d22c-4409-8898-05e0d9e0c611";

    #[test]
    fn exactly_the_expected_host_and_serial_or_nothing() {
        let acceptable = |name: &str| match name {
            "GITHUB_ACTIONS" => "true", "RUNNER_ENVIRONMENT" => "github-hosted",
            "GITHUB_REPOSITORY" => "WehaoColion/TenRate", "GITHUB_JOB" => "storage-growth-emulator", _ => "",
        }.to_owned();
        assert!(hosted(acceptable));
        for name in ["GITHUB_ACTIONS", "RUNNER_ENVIRONMENT", "GITHUB_REPOSITORY", "GITHUB_JOB"] {
            assert!(!hosted(|key| if key == name { "wrong".into() } else { acceptable(key) }));
        }
        assert_eq!(selected_serial(SINGLE, None).as_deref(), Some(SERIAL));
        assert_eq!(selected_serial(SINGLE, Some(SERIAL)).as_deref(), Some(SERIAL));
        for devices in [format!("{SINGLE}emulator-5556\toffline\n"), SINGLE.replace(SERIAL,"phone-123"),
                         SINGLE.replace("\tdevice","\toffline"), "nothing connected".into()] {
            assert!(selected_serial(&devices, None).is_none());
        }
        assert!(selected_serial(SINGLE, Some("emulator-5556")).is_none());
    }

    fn read_replay(last_boot: &str) -> VecDeque<(&'static [&'static str], String)> {
        [(DEVICE, SINGLE.into()), (AVD, "test\r\nOK\r\n".into()),
         (IDENTITY, format!("1\r\n\r\n35\r\n{FIRST}\r\n")),
         (EVENTS, "--------- beginning of events\n1730000000.700 550 551 I am_anr  : [0,3,com.google.android.apps.nexuslauncher,1,Wait]\n1730000000.710 550 551 I am_anr  : [0,2,com.ofairyo.gridtimer:worker,1,Broadcast]\n1730000000.720 550 551 I am_crash: [0,2,com.ofairyo.gridtimer,1,AppError]\n1730000000.800 550 551 I am_anr  : [0,8,com.ofairyo.gridtimer.other,1,hidden]\n".into()),
         (FOCUS, "  mCurrentFocus=Window{abcd u0 AppNotRespondingDialog}\n  other record\n".into()),
         (BOOT, last_boot.into())].into()
    }

    fn simulated_read(
        mut expected: VecDeque<(&'static [&'static str], String)>,
    ) -> impl FnMut(&[&str]) -> Result<String, String> {
        move |args| {
            let (want, body) = expected.pop_front().expect("unexpected command");
            if want == DEVICE { assert_eq!(args, want); }
            else { assert_eq!(&args[..2], ["-s", SERIAL]); assert_eq!(&args[2..], want); }
            Ok(body)
        }
    }

    #[test]
    fn a_launcher_dialog_does_not_hide_app_anr_or_crash_evidence() {
        let record = collect_guest(Some(SERIAL), simulated_read(read_replay(FIRST))).unwrap();
        assert!(record.contains("seen=am_anr package=com.google.android.apps.nexuslauncher records=1"));
        assert!(record.contains("seen=am_anr package=com.ofairyo.gridtimer records=1"));
        assert!(record.contains("seen=am_crash package=com.ofairyo.gridtimer records=1"));
        assert!(record.contains("AppNotRespondingDialog"));
        assert!(!record.contains("other record") && !record.contains("hidden") && !record.contains("Broadcast"));
    }

    #[test]
    fn report_withholds_unknown_device_and_replaced_boot() {
        let no_guest = collect_guest(None, simulated_read(VecDeque::from([(DEVICE, "List of devices attached\nphone\tdevice\n".into())])));
        assert!(no_guest.unwrap_err().contains("unique"));
        let wrong_avd = collect_guest(None, simulated_read(VecDeque::from([(DEVICE, SINGLE.into()), (AVD, "different\nOK\n".into())])));
        assert!(wrong_avd.unwrap_err().contains("disposable"));
        assert!(collect_guest(None, simulated_read(read_replay(SECOND))).unwrap_err().contains("changed"));
    }

    #[test]
    fn empty_event_capture_is_not_a_zero_anr_receipt() {
        let mut replay = read_replay(FIRST);
        replay[3].1.clear();
        let proof = collect_guest(None, simulated_read(replay)).unwrap();
        assert!(proof.contains("event_buffer=unavailable_or_empty_no_conclusion"));
        assert!(!proof.contains("package=com.ofairyo.gridtimer records=0"));
    }
}
