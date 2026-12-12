//! Signed Android API 35 acceptance for work/game timer mode selection and reminders.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    thread::sleep,
    time::{Duration, Instant},
};

const PACKAGE: &str = "com.ofairyo.gridtimer";
const ACTIVITY: &str = "com.ofairyo.gridtimer/.MainActivity";
#[allow(dead_code)]
#[path = "../native/gridtimer_native/src/android_release_identity.rs"]
mod android_release_identity;
mod android_fresh_hierarchy;
use android_release_identity::{installed_version, ANDROID_APP_VERSION as VERSION};
const MODE_WORK_ID: &str = "game_timer_mode_work";
const MODE_GAME_ID: &str = "game_timer_mode_game";
const GAME_ACTION: &str = "com.ofairyo.gridtimer.action.GAME_TIMER_REMINDER";

#[derive(Clone, Debug)]
struct Node {
    text: String,
    description: String,
    resource_id: String,
    bounds: [i32; 4],
}

fn adb(args: &[&str]) -> Result<Output, String> {
    Command::new("adb").args(args).output().map_err(|error| error.to_string())
}

fn cmd(args: &[&str]) -> Result<String, String> {
    let output = adb(args)?;
    if !output.status.success() {
        return Err(format!("adb {args:?}: {}", String::from_utf8_lossy(&output.stderr)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn attr(xml: &str, name: &str) -> String {
    let marker = format!("{name}=\"");
    xml.find(&marker).and_then(|index| {
        let tail = &xml[index + marker.len()..];
        tail.find('"').map(|end| tail[..end].to_owned())
    }).unwrap_or_default()
}

fn nodes(xml: &str) -> Vec<Node> {
    xml.split("<node ").skip(1).filter_map(|entry| {
        let head = entry.split('>').next()?;
        let raw = attr(head, "bounds");
        let numbers: Vec<i32> = raw
            .split(|ch: char| !ch.is_ascii_digit() && ch != '-')
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse().ok())
            .collect();
        if numbers.len() != 4 { return None; }
        Some(Node {
            text: attr(head, "text"),
            description: attr(head, "content-desc"),
            resource_id: attr(head, "resource-id"),
            bounds: [numbers[0], numbers[1], numbers[2], numbers[3]],
        })
    }).collect()
}

fn dump() -> Result<String, String> {
    android_fresh_hierarchy::fresh_hierarchy(cmd, "/sdcard/game_mode.xml", 5)
}

fn capture(root: &Path, name: &str) -> Result<String, String> {
    let xml = dump()?;
    fs::write(root.join(format!("{name}.xml")), &xml).map_err(|e| e.to_string())?;
    let image = adb(&["exec-out", "screencap", "-p"])?;
    if !image.status.success() || !image.stdout.starts_with(b"\x89PNG") {
        return Err(format!("{name}: screenshot not available"));
    }
    fs::write(root.join(format!("{name}.png")), image.stdout).map_err(|e| e.to_string())?;
    Ok(xml)
}

fn find_node(xml: &str, selector: &str) -> Option<Node> {
    nodes(xml).into_iter().find(|node| {
        node.resource_id.ends_with(selector) ||
        node.text == selector ||
        node.description == selector ||
        (selector == MODE_WORK_ID &&
            (node.description.contains("工作模式") || node.text == "工作")) ||
        (selector == MODE_GAME_ID &&
            (node.description.contains("游戏模式") || node.text == "游戏"))
    })
}

fn find_any(xml: &str, labels: &[&str]) -> Option<Node> {
    // The resume badge and the resume button share a label. Only the
    // action row is below the mode selector in the focus card.
    let top = find_node(xml, MODE_GAME_ID)?.bounds[3];
    nodes(xml).into_iter().filter(|node| node.bounds[1] >= top).find(|node| {
        labels.iter().any(|label| node.text == *label || node.description == *label)
    })
}

fn tap(node: &Node) -> Result<(), String> {
    let x = (node.bounds[0] + node.bounds[2]) / 2;
    let y = (node.bounds[1] + node.bounds[3]) / 2;
    cmd(&["shell", "input", "tap", &x.to_string(), &y.to_string()])?;
    sleep(Duration::from_millis(700));
    Ok(())
}

fn tap_id(selector: &str) -> Result<String, String> {
    let xml = dump()?;
    let node = find_node(&xml, selector)
        .ok_or_else(|| format!("Missing accessible selector control {selector}"))?;
    tap(&node)?;
    dump()
}

fn tap_label(labels: &[&str]) -> Result<(), String> {
    for _ in 0..12 {
        let xml = dump()?;
        if let Some(node) = find_any(&xml, labels) {
            tap(&node)?;
            return Ok(());
        }
        sleep(Duration::from_millis(450));
    }
    Err(format!("None of the required controls were visible: {labels:?}"))
}

fn alarm_snapshot() -> Result<String, String> {
    cmd(&["shell", "dumpsys", "alarm"])
}

fn game_alarm_pending(report: &str) -> Result<bool, String> {
    // Historical delivery and cancellation entries survive a real cancel.
    let (live, _) = report.split_once("Pending user blocked background alarms:")
        .ok_or("Incomplete alarm dump: active section has no closing boundary")?;
    let (_, pending) = live.split_once(" pending alarms:")
        .or_else(|| live.split_once("Pending alarm batches:"))
        .or_else(|| live.split_once("Pending alarms:"))
        .ok_or("Missing active alarm section in dumpsys alarm")?;
    let active_tag = format!("tag=*walarm*:{GAME_ACTION}");
    Ok(pending.lines().any(|line| line.trim() == active_tag))
}

fn active_game_notification() -> Result<bool, String> {
    let keys = cmd(&["shell", "cmd", "notification", "list"])?;
    if keys.contains("Unknown command") || keys.contains("Exception") {
        return Err("Android did not provide the active notification list".into());
    }
    Ok(keys.lines().any(|key| {
        let mut parts = key.trim().split('|');
        parts.nth(1) == Some(PACKAGE) && parts.next() == Some("78001")
    }))
}

fn observe_reminder(root: &Path, resumed: Instant) -> Result<(), String> {
    // The first few active seconds precede restart and pause. Allow for
    // emulator scheduling and the platform's inexact alarm fallback.
    loop {
        if active_game_notification()? { break; }
        if resumed.elapsed() > Duration::from_secs(900) {
            return Err("No visible game reminder within 15 minutes of resume".into());
        }
        sleep(Duration::from_secs(5));
    }
    let seconds = resumed.elapsed().as_secs();
    fs::write(root.join("game_reminder_elapsed.txt"), format!("seconds_after_resume={seconds}\n"))
        .map_err(|e| e.to_string())?;
    if seconds < 480 { return Err(format!("Unexpected early reminder {seconds}s after resume")); }
    cmd(&["shell", "cmd", "statusbar", "expand-notifications"])?;
    sleep(Duration::from_millis(900));
    let result = capture(root, "10_game_reminder_delivered");
    cmd(&["shell", "cmd", "statusbar", "collapse"])?;
    result?;
    wait_alarm(true, root, "10_game_next_alarm")?;
    println!("Visible game notification 78001 after {seconds}s from resume, next alarm armed.");
    Ok(())
}

fn wait_alarm(expected: bool, root: &Path, phase: &str) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(12);
    let mut last = String::new();
    while Instant::now() < deadline {
        last = alarm_snapshot()?;
        let present = game_alarm_pending(&last).inspect_err(|_| {
            let _ = fs::write(root.join(format!("{phase}_unreadable.txt")), &last);
        })?;
        if present == expected {
            fs::write(root.join(format!("{phase}_alarm.txt")), &last).map_err(|e| e.to_string())?;
            return Ok(());
        }
        sleep(Duration::from_millis(550));
    }
    fs::write(root.join(format!("{phase}_alarm_unexpected.txt")), &last).map_err(|e| e.to_string())?;
    Err(format!("{phase}: game alarm expected present={expected}, observed alarm receiver={}",
        game_alarm_pending(&last)?))
}

fn require_selected(xml: &str, resource_id: &str, selected_text: &str) -> Result<(), String> {
    let node = find_node(xml, resource_id)
        .ok_or_else(|| format!("Mode selector control {resource_id} is not visible"))?;
    if !node.description.contains(selected_text) {
        return Err(format!("Expected {resource_id} to announce selected mode {selected_text:?}, got {:?}", node.description));
    }
    Ok(())
}

fn run(root: &Path) -> Result<(), String> {
    cmd(&["wait-for-device"])?;
    let package = cmd(&["shell", "dumpsys", "package", PACKAGE])?;
    installed_version(&package)?;
    let sdk = cmd(&["shell", "getprop", "ro.build.version.sdk"])?;
    if sdk.trim() != "35" { return Err(format!("Expected Android API 35, observed {}", sdk.trim())); }

    cmd(&["shell", "pm", "clear", PACKAGE])?;
    cmd(&["shell", "pm", "grant", PACKAGE, "android.permission.POST_NOTIFICATIONS"])?;
    let _ = cmd(&["shell", "cmd", "locale", "set-app-locales", PACKAGE, "--locales", "zh-CN"]);
    let _ = cmd(&["logcat", "-c"]);
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;

    let mut home = capture(root, "01_home_default_work")?;
    for _ in 0..15 {
        if find_node(&home, MODE_WORK_ID).is_some() && find_node(&home, MODE_GAME_ID).is_some() { break; }
        sleep(Duration::from_millis(500));
        home = capture(root, "01_home_default_work")?;
    }
    require_selected(&home, MODE_WORK_ID, "工作模式，当前已选中")?;
    if find_node(&home, MODE_GAME_ID).is_none() {
        return Err("Game mode selector did not render on the suggested-action card".into());
    }

    let game = tap_id(MODE_GAME_ID)?;
    require_selected(&game, MODE_GAME_ID, "游戏模式，当前已选中")?;
    capture(root, "02_game_mode_selected")?;

    tap_label(&["开始", "开始计时", "开始任务"])?;
    capture(root, "03_game_timer_started")?;
    wait_alarm(true, root, "04_game_alarm_scheduled")?;

    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(2));
    home = capture(root, "05_game_mode_after_restart")?;
    require_selected(&home, MODE_GAME_ID, "游戏模式，当前已选中")?;
    wait_alarm(true, root, "06_game_alarm_rearmed_after_restart")?;

    tap_label(&["暂停", "暂停计时"])?;
    capture(root, "07_game_timer_paused")?;
    wait_alarm(false, root, "08_game_alarm_cancelled_while_paused")?;

    let resumed = Instant::now();
    tap_label(&["继续", "继续任务", "继续计时", "开始计时"])?;
    capture(root, "09_game_timer_resumed")?;
    wait_alarm(true, root, "10_game_alarm_rearmed_after_resume")?;
    observe_reminder(root, resumed)?;

    let work = tap_id(MODE_WORK_ID)?;
    require_selected(&work, MODE_WORK_ID, "工作模式，当前已选中")?;
    capture(root, "11_work_mode_restored")?;
    wait_alarm(false, root, "12_game_alarm_cancelled_on_work_switch")?;
    if active_game_notification()? {
        return Err("A stale game reminder remained after switching back to work".into());
    }

    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(2));
    home = capture(root, "13_work_mode_after_restart")?;
    require_selected(&home, MODE_WORK_ID, "工作模式，当前已选中")?;

    let runtime = cmd(&["logcat", "-d", "-s", "AndroidRuntime:E"])?;
    fs::write(root.join("android_runtime.log"), &runtime).map_err(|e| e.to_string())?;
    if runtime.contains("FATAL EXCEPTION") {
        return Err("The game-mode exercise produced an AndroidRuntime fatal exception".into());
    }
    Ok(())
}

fn main() {
    let root = env::args_os().nth(1).map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("game_mode_evidence"));
    if let Err(error) = fs::create_dir_all(&root) {
        eprintln!("Could not create evidence directory: {error}");
        std::process::exit(2);
    }
    let result = run(&root);
    let report = match &result {
        Ok(()) => format!(
            "# Android {VERSION} work/game mode acceptance\n\n\
             PASS: signed candidate installed on API 35; work is the default; \
             game mode selection persisted across force-stop; the ten-minute alarm \
             was present while running, re-armed after restart and resume, cancelled \
             on pause and work-mode switch; a real game notification arrived, the next \
             interval was armed and switching to work cleared the notification; work mode survived restart. \
             Screenshots, accessibility hierarchies, alarm dumps and runtime logs are attached.\n"
        ),
        Err(error) => format!(
            "# Android {VERSION} work/game mode acceptance\n\n\
             FAILED / NOT VERIFIED: {error}\n\
             Do not treat this candidate as device-accepted.\n"
        ),
    };
    let _ = fs::write(root.join("report.md"), &report);
    println!("{report}");
    if result.is_err() { std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cancelled_alarm_history_cannot_stand_in_for_pending_delivery() {
        let tag = format!("tag=*walarm*:{GAME_ACTION}");
        let report = |pending: &str| format!(
            "  1 pending alarms: \n    RTC_WAKEUP #1: Alarm{{...}}\n      {pending}\n  Pending user blocked background alarms: \n{tag}\n");
        assert_eq!(game_alarm_pending(&report(&tag)), Ok(true));
        assert_eq!(game_alarm_pending(&report("tag=*walarm*:another.action")), Ok(false));
        assert!(game_alarm_pending(&tag).is_err());
    }
}
