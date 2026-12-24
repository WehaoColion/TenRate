use super::{android_board_adb, android_fresh_hierarchy, android_launcher_overlay};
use std::{path::Path, thread::sleep, time::Duration};

// Preflight for functional tests only. Never repeat Wait on consecutive
// sightings: identical fresh hierarchies do not prove separate ANR events.
pub fn await_owner(
    root: &Path, phase: &str, owners: &[&str], required: usize,
) -> Result<String, String> {
    await_owner_until(root, phase, owners, required, std::time::Instant::now() + Duration::from_secs(90))
}

// Callers may spend part of the original preflight budget preparing the
// foreground. A re-park never grants another 90 seconds.
pub fn await_owner_until(
    root: &Path, phase: &str, owners: &[&str], required: usize, deadline: std::time::Instant,
) -> Result<String, String> {
    let mut state = Preflight::default();
    let mut poll = 0usize;
    let mut missing = 0usize;
    let mut bounded = |args: &[&str]| {
        let left = deadline.checked_duration_since(std::time::Instant::now()).filter(|d| !d.is_zero())
            .ok_or_else(|| format!("{phase}: foreground deadline"))?;
        android_board_adb::output_with_limits(phase, args, left.min(Duration::from_secs(15)), Duration::from_secs(2))
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    };
    while std::time::Instant::now() < deadline {
        poll += 1;
        let xml = match android_fresh_hierarchy::fresh_hierarchy(
            &mut bounded, "/sdcard/tenrate_functional_foreground.xml", 1) {
            Ok(xml) => xml,
            Err(error) if transient_root(&error) && missing < 3 => {
                // A missing observation cannot count toward clean consecutive owners,
                // nor establish that a previously seen ANR went away.
                missing += 1;
                state.clean = 0;
                std::fs::write(root.join(format!("{phase}.poll-{poll}.error.txt")), &error)
                    .map_err(|e| e.to_string())?;
                sleep(Duration::from_millis(550).min(deadline.saturating_duration_since(std::time::Instant::now())));
                continue;
            }
            Err(error) => return Err(error),
        };
        let action = state.observe(&xml, owners, required);
        if poll == 1 || !matches!(action, Action::Poll) {
            std::fs::write(root.join(format!("{phase}.poll-{poll}.xml")), &xml)
                .map_err(|e| e.to_string())?;
        }
        match action {
            Action::Wait => { android_launcher_overlay::wait_once(root, &xml, &mut bounded)?; }
            Action::Ready if std::time::Instant::now() < deadline => return Ok(xml),
            Action::OtherError => return Err(format!("{phase}: unexpected system error dialog")),
            _ => {}
        }
        sleep(Duration::from_secs(3).min(deadline.saturating_duration_since(std::time::Instant::now())));
    }
    Err(format!("{phase}: no verified foreground within 90 seconds"))
}

#[derive(Debug, PartialEq, Eq)]
enum Action { Poll, Wait, Ready, OtherError }
#[derive(Default)]
struct Preflight { showing: bool, clean: usize }
impl Preflight {
    fn observe(&mut self, xml: &str, owners: &[&str], required: usize) -> Action {
        if android_launcher_overlay::is_waitable_launcher(xml) {
            self.clean = 0;
            return if std::mem::replace(&mut self.showing, true) { Action::Poll } else { Action::Wait };
        }
        self.showing = false;
        if dialog_visible(xml) { return Action::OtherError; }
        let owner = xml.split_once("<node ").and_then(|(_, n)| n.split_once('>'))
            .and_then(|(n, _)| n.split_ascii_whitespace().find_map(|s| s.strip_prefix("package=\"")))
            .and_then(|s| s.split_once('"')).map(|(a, _)| a);
        self.clean = if owner.is_some_and(|a| owners.contains(&a)) { self.clean + 1 } else { 0 };
        if self.clean >= required { Action::Ready } else { Action::Poll }
    }
}

fn dialog_visible(xml: &str) -> bool {
    ["android:id/aerr_wait", "android:id/aerr_close", "android:id/aerr_restart"]
        .iter().any(|id| xml.contains(&format!("resource-id=\"{id}\"")))
}

pub fn await_home(root: &Path) -> Result<(), String> {
    android_board_adb::text("functional HOME start",
        &["shell","am","start","-W","-a","android.intent.action.MAIN","-c","android.intent.category.HOME"])?;
    await_owner(root, "functional-home", &["com.google.android.apps.nexuslauncher", "com.android.launcher3"], 3)
        .map(|_| ())
}

#[test]
fn persistent_popup_is_one_wait_not_a_pass() {
    let dialog = r#"<node package="android" enabled="true" text="Pixel Launcher isn't responding" resource-id="android:id/alertTitle"/><node package="android" enabled="true" clickable="true" resource-id="android:id/aerr_wait" bounds="[70,1296][1010,1422]"/>"#;
    let clean = r#"<node package="com.android.settings" />"#;
    let owners = ["com.android.settings"];
    let mut s = Preflight::default();
    assert_eq!(s.observe(dialog, &owners, 2), Action::Wait);
    for _ in 0..8 { assert_eq!(s.observe(dialog, &owners, 2), Action::Poll); }
    assert_eq!(s.observe(&dialog.replace("Pixel Launcher", "tenfold"), &owners, 2), Action::OtherError);
    assert_eq!(s.observe(clean, &owners, 2), Action::Poll);
    assert_eq!(s.observe(dialog, &owners, 2), Action::Wait);
    assert_eq!(s.observe(clean, &owners, 2), Action::Poll);
    assert_eq!(s.observe(clean, &owners, 2), Action::Ready);
}

// ADB includes its invocation before stderr; match the actual bridge diagnostic.
fn transient_root(error: &str) -> bool {
    error.lines().any(|line| line.trim_end().ends_with("ERROR: null root node returned by UiTestAutomationBridge."))
}

#[test]
fn retry_only_observed_null_root() {
    assert!(transient_root("Fresh Android accessibility hierarchy unavailable: functional-home: adb cmd (exit status: 1): ERROR: null root node returned by UiTestAutomationBridge.\ncat: no such file"));
    for e in ["Board ADB deadline", "device disconnected", "Permission Denial", "cat: no such file", "Incomplete Android accessibility hierarchy"] {
        assert!(!transient_root(e));
    }
}
