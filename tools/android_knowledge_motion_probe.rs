// v3.0.3.31 - Verify nested knowledge-page Push/Pop on a signed Android emulator.
// v3.0.2.45 - Require fresh, complete accessibility evidence.
// v3.0.2.41 - Preserve independent motion gate and emit Android frame bottleneck counters.
// v3.0.2.33 - Share release identity and visible navigation evidence.
//! Android API 35 smoke and visual evidence for the knowledge workspace.
//! The driver runs only against an installed signed APK, never a mocked UI.
use std::{env, fs, path::{Path, PathBuf}, process::{Command, Output}, thread::sleep, time::Duration};

const PACKAGE: &str = "com.ofairyo.gridtimer";
const ACTIVITY: &str = "com.ofairyo.gridtimer/.MainActivity";
#[allow(dead_code)]
#[path = "../native/gridtimer_native/src/android_release_identity.rs"]
mod android_release_identity;
mod android_directory_bursts;
mod android_directory_evidence;
mod android_knowledge_motion_replay;
use android_release_identity::installed_version;
use android_directory_evidence::prove_directory;
use android_knowledge_motion_replay::{ImeStableMarker, FOLDER};
const PARENT_PAGE: &str = ImeStableMarker::new("7319468205370614").as_str();
const CHILD_PAGE: &str = ImeStableMarker::new("862753190426581").as_str();

#[derive(Clone)]
struct Node {
    label: String,
    description: String,
    class_name: String,
    in_app: bool,
    enabled: bool,
    clickable: bool,
    focused: bool,
    bounds: [i32; 4],
}

fn adb(args: &[&str]) -> Result<Output, String> {
    Command::new("adb").args(args).output().map_err(|e| e.to_string())
}
fn cmd(args: &[&str]) -> Result<String, String> {
    let out = adb(args)?;
    if !out.status.success() {
        return Err(format!("adb {args:?}: {}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
fn attr(xml: &str, name: &str) -> String {
    let marker = format!("{name}=\"");
    xml.find(&marker).and_then(|index| {
        let tail = &xml[index + marker.len()..];
        tail.find('"').map(|stop| tail[..stop].to_owned())
    }).unwrap_or_default()
}
fn elements(xml: &str) -> Vec<Node> {
    xml.split("<node ").skip(1).filter_map(|entry| {
        let head = entry.split('>').next()?;
        let raw = attr(head, "bounds");
        let bounds: Vec<i32> = raw.split(|c: char| !c.is_ascii_digit() && c != '-')
            .filter(|part| !part.is_empty()).filter_map(|part| part.parse().ok()).collect();
        if bounds.len() != 4 { return None; }
        Some(Node {
            label: attr(head, "text"),
            description: attr(head, "content-desc"),
            class_name: attr(head, "class"),
            in_app: attr(head, "package") == PACKAGE,
            enabled: attr(head, "enabled") == "true",
            clickable: attr(head, "clickable") == "true",
            focused: attr(head, "focused") == "true",
            bounds: [bounds[0], bounds[1], bounds[2], bounds[3]],
        })
    }).collect()
}
mod android_fresh_hierarchy;
mod android_launcher_overlay;
mod android_launcher_ready;
fn dump() -> Result<String, String> {
    android_fresh_hierarchy::fresh_hierarchy(cmd, "/sdcard/knowledge_appearance.xml", 6)
}
fn capture(dir: &Path, title: &str) {
    if let Ok(xml) = dump() { let _ = fs::write(dir.join(format!("{title}.xml")), xml); }
    if let Ok(out) = adb(&["exec-out", "screencap", "-p"]) {
        if out.status.success() && out.stdout.starts_with(b"\x89PNG") {
            let _ = fs::write(dir.join(format!("{title}.png")), out.stdout);
        }
    }
}
fn find(labels: &[&str]) -> Result<Option<Node>, String> {
    let view = elements(&dump()?);
    for exact in [true, false] {
        for label in labels {
            if let Some(node) = view.iter().find(|node| {
                let visible = node.bounds[2] > node.bounds[0] &&
                    node.bounds[3] > node.bounds[1];
                visible && if exact {
                    node.label == *label || node.description == *label
                } else {
                    node.label.contains(label) || node.description.contains(label)
                }
            }) { return Ok(Some(node.clone())); }
        }
    }
    Ok(None)
}
fn tap(node: &Node) -> Result<(), String> {
    let x = (node.bounds[0] + node.bounds[2]) / 2;
    let y = (node.bounds[1] + node.bounds[3]) / 2;
    cmd(&["shell", "input", "tap", &x.to_string(), &y.to_string()])?;
    sleep(Duration::from_millis(950));
    Ok(())
}
fn tap_any(labels: &[&str]) -> Result<bool, String> {
    if let Some(node) = find(labels)? { tap(&node)?; Ok(true) } else { Ok(false) }
}
fn swipe() -> Result<(), String> {
    cmd(&["shell", "input", "swipe", "535", "1820", "535", "720", "500"])?;
    sleep(Duration::from_millis(800));
    Ok(())
}
fn clear_system_dialog(root: &Path) -> Result<(), String> {
    for _ in 0..3 {
        let ui = dump()?;
        if ui.contains("Allow tenfold to send you notifications") {
            if tap_any(&["Allow", "允许"])? { continue; }
        }
        if android_launcher_overlay::wait_once(root, &ui, cmd)? {continue;}
        break;
    }
    Ok(())
}
fn directory(root: &Path) -> Result<(), String> {
    for step in 0..13 {
        clear_system_dialog(root)?;
        let view = dump()?;
        if root_directory(&view) {
            capture(root, "02_directory");
            return Ok(());
        }
        if step == 0 { capture(root, "01_started"); }
        if tap_any(&["文档库", "管理文档库", "页面与文件夹", "Knowledge directory", "Directory"])? { continue; }
        if tap_any(&["知识", "Knowledge", "Notes"])? { continue; }
        if tap_any(&["目录"])? { continue; }
        swipe()?;
    }
    capture(root, "02_directory_not_found");
    Err("Could not reach the Android knowledge hierarchy and its create actions".into())
}
const CONFIRM: &[&str] = &["确定", "OK", "Confirm"];
const NEW_CHILD: &[&str] = &["新建子页面或子文件夹", "New subpage or subfolder", "新建 ▾", "New ▾"];

fn app_nodes(xml: &str) -> Vec<Node> {
    elements(xml).into_iter().filter(|node| {
        node.in_app && node.bounds[2] > node.bounds[0] && node.bounds[3] > node.bounds[1]
    }).collect()
}

fn unique(nodes: &[Node], matches: impl Fn(&Node) -> bool) -> Option<&Node> {
    let mut hits = nodes.iter().filter(|node| matches(node));
    let hit = hits.next()?;
    hits.next().is_none().then_some(hit)
}

fn has_label(node: &Node, labels: &[&str]) -> bool {
    labels.contains(&node.label.as_str()) || labels.contains(&node.description.as_str())
}

fn name_dialog(nodes: &[Node], folder: bool) -> Option<(&Node, &Node)> {
    let headings = if folder { ["新建文件夹", "New folder"] } else { ["新建页面", "New page"] };
    unique(nodes, |n| has_label(n, &headings))?;
    unique(nodes, |n| has_label(n, &["取消", "Cancel"]))?;
    let label = unique(nodes, |n| has_label(n, CONFIRM))?;
    let field = unique(nodes, |n| n.class_name.ends_with("EditText"))?;
    (field.enabled && field.bounds[2] - field.bounds[0] > 60).then_some((field, label))
}

fn ready_confirmation<'a>(nodes: &'a [Node], folder: bool, title: &str) -> Result<&'a Node, String> {
    let (field, label) = name_dialog(nodes, folder).ok_or("Lost the unique name dialog before confirmation")?;
    if !field.focused || field.label != title || title.is_empty() {
        return Err(format!("Expected focused title {title:?}, got {:?} (focused={}); not submitting",
            field.label, field.focused));
    }
    // The label itself is enabled even when the surrounding Compose button is disabled.
    let [l, t, r, b] = label.bounds;
    let button = unique(nodes, |n| n.clickable && n.bounds[0] <= l && n.bounds[1] <= t
        && n.bounds[2] >= r && n.bounds[3] >= b).ok_or("Missing or ambiguous confirmation button")?;
    if !button.enabled || !label.enabled { return Err("Confirmation button disabled".into()); }
    Ok(label)
}

// Store exactly the hierarchy used for the decision, not a second, later dump.
fn evidence_view(root: &Path, evidence: &str) -> Result<String, String> {
    let xml = dump()?;
    fs::write(root.join(format!("{evidence}.xml")), &xml).map_err(|e| e.to_string())?;
    capture_motion_frame(root, evidence);
    Ok(xml)
}

fn submit_name(root: &Path, title: &str, folder: bool, evidence: &str) -> Result<(), String> {
    let opened = app_nodes(&evidence_view(root, evidence)?);
    let (field, _) = name_dialog(&opened, folder).ok_or("Expected the active create dialog")?;
    if !field.label.is_empty() { return Err("Create field is not empty".into()); }
    tap(field)?;
    let focused = app_nodes(&dump()?);
    let (field, _) = name_dialog(&focused, folder).ok_or("Lost the create dialog after tapping")?;
    if !field.focused || !field.label.is_empty() {
        return Err("Expected one empty, focused app name field before typing".into());
    }
    // Match the save probe's four-digit pacing. Never retry input or tap a
    // suggestion: a Pinyin candidate can exist while the real EditText is empty.
    for chunk in title.as_bytes().chunks(4) {
        let digits = std::str::from_utf8(chunk).map_err(|e| e.to_string())?;
        cmd(&["shell", "input", "text", digits])?;
        sleep(Duration::from_millis(120));
    }
    let entered = app_nodes(&evidence_view(root, &format!("{evidence}_entered"))?);
    tap(ready_confirmation(&entered, folder, title)?)
}

fn create_folder(root: &Path) -> Result<(), String> {
    if !tap_any(&["新建子文件夹", "New subfolder"])? {
        return Err("Create-folder action not visible".into());
    }
    submit_name(root, FOLDER, true, "03_create_folder_dialog")?;
    sleep(Duration::from_secs(2));
    let state = evidence_view(root, "04_folder_created")?;
    if !prove_directory(&state, Some(FOLDER)) {
        return Err("The real app did not open the newly named folder after confirmation".into());
    }
    if cmd(&["shell", "pidof", PACKAGE])?.trim().is_empty() {
        return Err("App exited after adding a knowledge folder".into());
    }
    Ok(())
}

fn root_directory(xml: &str) -> bool {
    use android_directory_evidence::{identity_title, native_directory_identity};
    let mut identities = native_directory_identity(xml);
    prove_directory(xml, None) &&
        matches!(identities.next().and_then(identity_title), Some("全部资料" | "All materials")) &&
        identities.next().is_none()
}

fn folder_row(xml: &str) -> Option<Node> {
    if !root_directory(xml) { return None; }
    unique(&app_nodes(xml), |n| n.enabled && n.label == FOLDER).cloned()
}

fn active_editor(xml: &str, title: &str) -> bool {
    let nodes = app_nodes(xml);
    // An open naming dialog, breadcrumb or child row is not the active editor.
    nodes.iter().any(|n| has_label(n, NEW_CHILD)) &&
        unique(&nodes, |n| n.class_name.ends_with("EditText") && n.enabled && n.label == title).is_some()
}

fn title_editor_visible(title: &str) -> Result<bool, String> {
    Ok(active_editor(&dump()?, title))
}
fn wait_for_title_editor(title: &str, root: &Path, evidence: &str) -> Result<(), String> {
    for _ in 0..8 {
        if title_editor_visible(title)? { return Ok(()); }
        sleep(Duration::from_millis(450));
    }
    let xml = dump()?;
    fs::write(root.join(format!("{evidence}_missing_title.xml")), xml).map_err(|e| e.to_string())?;
    Err(format!("Expected the active knowledge editor title field to be {title}"))
}
fn fill_create_page_dialog(root: &Path, title: &str, evidence: &str) -> Result<(), String> {
    submit_name(root, title, false, evidence)?;
    sleep(Duration::from_millis(1_500));
    wait_for_title_editor(title, root, evidence)
}
fn create_parent_page(root: &Path) -> Result<(), String> {
    if !tap_any(&["新建子页面", "New subpage"])? {
        return Err("Root directory create-page action not visible".into());
    }
    fill_create_page_dialog(root, PARENT_PAGE, "07_parent_page")?;
    capture(root, "08_parent_page_editor");
    Ok(())
}
fn create_child_page(root: &Path) -> Result<(), String> {
    if !tap_any(NEW_CHILD)? {
        return Err("Parent editor child-page action not visible".into());
    }
    if !tap_any(&["子页面", "Subpage", "New subpage"])? {
        return Err("Child-page creation menu item not visible".into());
    }
    fill_create_page_dialog(root, CHILD_PAGE, "09_child_page_dialog")?;
    capture(root, "10_child_page_editor");
    Ok(())
}
fn nested_page_return_with_motion(root: &Path) -> Result<(), String> {
    cmd(&["shell", "input", "keyevent", "4"])?;
    sleep(Duration::from_millis(900));
    if !root_directory(&dump()?) {
        return Err("Could not return from the new test folder to the root directory".into());
    }
    create_parent_page(root)?;
    if !title_editor_visible(PARENT_PAGE)? {
        return Err("Parent page did not remain the active editor after creation".into());
    }
    cmd(&["shell", "rm", "-f", "/sdcard/knowledge_nested_page_motion.mp4"])?;
    cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "reset"])?;
    let mut recording = Command::new("adb")
        .args(["shell", "screenrecord", "--time-limit", "55", "--bit-rate", "6000000",
            "/sdcard/knowledge_nested_page_motion.mp4"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn().map_err(|e| e.to_string())?;
    sleep(Duration::from_millis(650));
    let result = (|| -> Result<(), String> {
        create_child_page(root)?;
        if !title_editor_visible(CHILD_PAGE)? {
            return Err("Child page did not become the active editor after creation".into());
        }
        cmd(&["shell", "input", "keyevent", "4"])?;
        sleep(Duration::from_millis(1_100));
        if !title_editor_visible(PARENT_PAGE)? {
            capture(root, "11_nested_back_failed");
            return Err("System Back did not restore the parent page editor after leaving its child page".into());
        }
        if title_editor_visible(CHILD_PAGE)? {
            capture(root, "11_nested_back_failed");
            return Err("Child page editor remained active after returning to its parent".into());
        }
        capture(root, "11_parent_restored_after_child_back");
        let frames = cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "framestats"])?;
        fs::write(root.join("nested_page_transition_framestats.txt"), frames).map_err(|e| e.to_string())?;
        cmd(&["shell", "input", "keyevent", "4"])?;
        sleep(Duration::from_millis(1_000));
        if !root_directory(&dump()?) {
            return Err("A second Back did not leave the parent page for the root directory".into());
        }
        capture(root, "12_root_restored_after_parent_back");
        Ok(())
    })();
    let status = recording.wait().map_err(|e| e.to_string())?;
    if !status.success() { return Err("Nested knowledge page screen recording failed".into()); }
    let file = root.join("knowledge_nested_page_motion.mp4");
    let local = file.to_str().ok_or("Invalid nested-page evidence path")?;
    cmd(&["pull", "/sdcard/knowledge_nested_page_motion.mp4", local])?;
    if fs::metadata(&file).map_err(|e| e.to_string())?.len() < 100_000 {
        return Err("Nested-page transition recording is missing or too small".into());
    }
    result?;
    Ok(())
}

// Confirm the emulator is actually evaluating animations instead of suppressing them.
fn assert_animations_enabled() -> Result<(), String> {
    for key in ["window_animation_scale", "transition_animation_scale", "animator_duration_scale"] {
        let value = cmd(&["shell", "settings", "get", "global", key])?;
        if value.trim() != "1" && value.trim() != "1.0" {
            return Err(format!("Animation acceptance invalid: {key}={}", value.trim()));
        }
    }
    Ok(())
}
fn capture_motion_frame(dir: &Path, title: &str) {
    if let Ok(out) = adb(&["exec-out", "screencap", "-p"]) {
        if out.status.success() && out.stdout.starts_with(b"\x89PNG") {
            let _ = fs::write(dir.join(format!("{title}.png")), out.stdout);
        }
    }
}
pub mod android_frame_timings;

// Record multiple navigation directions with animations enabled. The recording and
// actual Android frame timing report are required evidence, not optional screenshots.
fn open_folder_with_motion(root: &Path) -> Result<Option<String>, String> {
    // Creation automatically opens the folder; start the recording at its parent
    // so the first tap is a real navigation, not a tap on the current title.
    if prove_directory(&dump()?, Some(FOLDER)) {
        cmd(&["shell", "input", "keyevent", "4"])?;
        sleep(Duration::from_millis(800));
    }
    let folder = folder_row(&dump()?).ok_or("New knowledge folder cannot be opened")?;
    let x = ((folder.bounds[0] + folder.bounds[2]) / 2).to_string();
    let y = ((folder.bounds[1] + folder.bounds[3]) / 2).to_string();
    cmd(&["shell", "rm", "-f", "/sdcard/knowledge_motion.mp4"])?;
    cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "reset"])?;
    let mut recording = Command::new("adb")
        .args(["shell", "screenrecord", "--time-limit", "16", "--bit-rate", "6000000", "/sdcard/knowledge_motion.mp4"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn().map_err(|e| e.to_string())?;
    sleep(Duration::from_millis(750));
    let result = (|| -> Result<(), String> {
        cmd(&["shell", "input", "tap", &x, &y])?;
        sleep(Duration::from_millis(800));
        if !prove_directory(&dump()?, Some(FOLDER)) {
            return Err("Forward directory transition failed".into());
        }
        capture_motion_frame(root, "05_folder_opened");
        cmd(&["shell", "input", "keyevent", "4"])?;
        sleep(Duration::from_millis(800));
        let returned = folder_row(&dump()?).ok_or("Back navigation did not restore parent")?;
        let rx = ((returned.bounds[0] + returned.bounds[2]) / 2).to_string();
        let ry = ((returned.bounds[1] + returned.bounds[3]) / 2).to_string();
        cmd(&["shell", "input", "tap", &rx, &ry])?;
        sleep(Duration::from_millis(800));
        if !prove_directory(&dump()?, Some(FOLDER)) {
            return Err("Re-entry after back failed".into());
        }
        capture_motion_frame(root, "06_folder_reentered");
        Ok(())
    })();
    let frames = cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "framestats"]).and_then(|frames| {
        fs::write(root.join("knowledge_motion_framestats.txt"), &frames).map_err(|e| e.to_string())?;
        Ok(frames)
    });
    let status = recording.wait().map_err(|e| e.to_string());
    let file = root.join("knowledge_folder_motion.mp4");
    let pulled = file.to_str().ok_or_else(|| "Invalid evidence path".to_owned())
        .and_then(|local| cmd(&["pull", "/sdcard/knowledge_motion.mp4", local]));
    // Preserve both artifacts even after a failed navigation. A short video
    // with no transitions is then a symptom, not the reported root cause.
    result?;
    if !status?.success() { return Err("Android screenrecord failed".into()); }
    pulled?;
    let frames = frames?;
    if fs::metadata(&file).map_err(|e| e.to_string())?.len() < 100_000 {
        return Err("Motion recording is missing or too small".into());
    }
    let rendered = frames.lines().find_map(|line| line.trim().strip_prefix("Total frames rendered:")
        .and_then(|n| n.trim().parse::<u32>().ok())).unwrap_or(0);
    if rendered == 0 || !frames.contains("Janky frames:") {
        return Err("Android did not report usable frame timing".into());
    }
    fs::write(root.join("motion_metrics.txt"), frames.lines().filter(|line|
        line.contains("Total frames rendered:") || line.contains("Janky frames:") ||
        line.contains("percentile:")).collect::<Vec<_>>().join("\n")).map_err(|e| e.to_string())?;
    // Separate performance from screen recording and accessibility dumps. Both
    // stress SwiftShader and can hide the real application animation behavior.
    cmd(&["shell", "input", "keyevent", "4"])?;
    sleep(Duration::from_millis(900));
    let row = folder_row(&dump()?).ok_or("Folder missing from parent before timing")?;
    let rx = ((row.bounds[0] + row.bounds[2]) / 2).to_string();
    let ry = ((row.bounds[1] + row.bounds[3]) / 2).to_string();
    cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "reset"])?;
    android_knowledge_motion_replay::replay(&rx, &ry, |args| cmd(args).map(|_| ()), sleep)?;
    let timing = cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "framestats"])?;
    fs::write(root.join("motion_unrecorded_framestats.txt"), &timing).map_err(|e| e.to_string())?;
    let metric = |prefix: &str| timing.lines().find_map(|line|
        line.trim().strip_prefix(prefix)?.trim().split(|c: char| !c.is_ascii_digit()).next()?.parse::<u32>().ok());
    let total = metric("Total frames rendered:").ok_or("Missing unrecorded frame count")?;
    let janky = metric("Janky frames:").ok_or("Missing unrecorded janky frames")?;
    let p90 = metric("90th percentile:").ok_or("Missing unrecorded p90")?;
    let summary = format!("Unrecorded navigation: {total} frames, {janky} janky, p90 {p90}ms");
    fs::write(root.join("motion_unrecorded_metrics.txt"), &summary).map_err(|e| e.to_string())?;
    println!("{summary}");
    let stages = android_frame_timings::Samples::parse(&timing).report();
    fs::write(root.join("motion_frame_durations.txt"), &stages).map_err(|e| e.to_string())?;
    println!("Unrecorded frame stage durations:\n{stages}");
    // Diagnose the same retained rows after timing. No extra device requests or gate conditions.
    let bursts = android_directory_bursts::report(&timing);
    println!("{bursts}");
    if let Err(error) = fs::write(root.join("motion_directory_bursts.txt"), bursts) {
        eprintln!("Unscored burst report not saved: {error}");
    }
    // Keep the original gate; these independent Android counters distinguish
    // scheduling, input, UI thread, upload and draw pressure for the next fix.
    let counters = timing.lines().filter(|line| {
        let line = line.trim();
        ["Number Missed Vsync:", "Number High input latency:", "Number Slow UI thread:",
         "Number Slow bitmap uploads:", "Number Slow issue draw commands:",
         "Number Frame deadline missed:", "Number Frame deadline missed (legacy):"]
            .iter().any(|prefix| line.starts_with(prefix))
    }).collect::<Vec<_>>().join("\n");
    println!("Unrecorded frame bottlenecks:\n{counters}");
    fs::write(root.join("motion_unrecorded_bottlenecks.txt"), &counters).map_err(|e| e.to_string())?;
    if !prove_directory(&dump()?, Some(FOLDER)) { return Err("Repeated navigation did not return to the folder".into()); }
    // Conservative emulator gate; this is not a claim of production 60fps.
    // Do not pass a sparse or overwhelmingly janky sample.
    if total < 40 || janky.saturating_mul(100) > total.saturating_mul(25) || p90 > 50 {
        return Ok(Some(format!("Motion frame budget not met: {summary}")));
    }
    Ok(None)
}
fn run(root: &Path) -> Result<String, String> {
    assert_animations_enabled()?;
    cmd(&["wait-for-device"])?;
    let package_info = cmd(&["shell", "dumpsys", "package", PACKAGE])?;
    let version = installed_version(&package_info)?;
    android_launcher_ready::await_home(root)?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(7));
    directory(root)?;
    create_folder(root)?;
    // Preserve both independent verdicts. A missed frame budget must not
    // prevent the signed app from exercising parent/child navigation.
    let budget_failure = open_folder_with_motion(root)?;
    if !prove_directory(&dump()?, Some(FOLDER)) {
        return Err("Folder navigation did not leave the app in the opened folder".into());
    }
    if let Err(error) = nested_page_return_with_motion(root) {
        return Err(match budget_failure {
            Some(budget) => format!("{budget}\nNested navigation: {error}"),
            None => error,
        });
    }
    if !root_directory(&dump()?) {
        return Err("Nested page acceptance did not finish at the knowledge root directory".into());
    }
    println!("PASS: Back restored the parent editor, then the root directory.");
    if let Some(error) = budget_failure { return Err(error); }
    Ok(format!("PASS: signed Android {version} launched with animation scales 1.0; folder navigation and its original frame budget passed; parent and child pages were created; Android system Back restored the parent editor before the second Back returned to the knowledge root; nested transition MP4 captured."))
}
fn main() {
    let path = env::args_os().nth(1).map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("knowledge_ui_evidence"));
    fs::create_dir_all(&path).expect("evidence directory");
    let result = run(&path);
    capture(&path, "05_final");
    let report = match &result {
        Ok(message) => format!("# Android knowledge motion simulator acceptance\n\n{message}\n\nOverall: PASS\n"),
        Err(error) => format!("# Android knowledge motion simulator acceptance\n\nFailure: {error}\n\nOverall: FAILED / NOT VERIFIED\n"),
    };
    fs::write(path.join("report.md"), &report).expect("report");
    println!("{report}");
    if result.is_err() { std::process::exit(1); }
}

#[cfg(test)]
mod create_tests {
    use super::*;

    fn dialog(value: &str, enabled: bool) -> String {
        // API 35, job 153496915180: the empty field was focused; only the
        // confirmation wrapper, not its TextView label, indicated disabled.
        format!(r#"<hierarchy>
          <node package="{PACKAGE}" text="新建文件夹" bounds="[183,524][543,625]"/>
          <node package="{PACKAGE}" class="android.widget.EditText" text="{value}" enabled="true" focused="true" bounds="[183,667][897,841]"/>
          <node package="{PACKAGE}" text="取消" bounds="[611,1032][686,1084]"/>
          <node package="{PACKAGE}" clickable="true" enabled="{enabled}" bounds="[745,995][897,1121]">
            <node package="{PACKAGE}" text="确定" enabled="true" bounds="[784,1032][859,1084]"/>
          </node>
        </hierarchy>"#)
    }

    #[test]
    fn numeric_motion_markers_keep_the_original_workload_and_distinct_identities() {
        assert_eq!([FOLDER.len(), PARENT_PAGE.len(), CHILD_PAGE.len()], [21, 16, 15]);
        for title in [FOLDER, PARENT_PAGE, CHILD_PAGE] {
            assert!(title.bytes().all(|b| b.is_ascii_digit()));
            assert_eq!([FOLDER, PARENT_PAGE, CHILD_PAGE].iter().filter(|s| s.contains(title)).count(), 1);
        }
    }

    #[test]
    fn ime_candidates_and_disabled_confirmations_do_not_submit() {
        let candidate = format!(r#"<node package="keyboard" text="{FOLDER}" bounds="[1,1450][999,1600]"/>"#);
        let rejected = |xml: &str| ready_confirmation(&app_nodes(xml), true, FOLDER).is_err();
        let failed = dialog("", false).replace("</hierarchy>", &format!("{candidate}</hierarchy>"));
        assert!(rejected(&failed));
        assert!(rejected(&dialog("", true)));
        assert!(rejected(&dialog(FOLDER, false)));
        assert!(rejected(&dialog(&FOLDER[1..], true)));
        assert!(rejected(&dialog(&format!("{FOLDER}1"), true)));
        let ready = dialog(FOLDER, true);
        assert!(!rejected(&ready));
        assert!(rejected(&ready.replace("focused=\"true\"", "focused=\"false\"")));
        assert!(rejected(&ready.replace("[183,667][897,841]", "[0,0][0,0]")));
        assert!(rejected(&ready.replace(PACKAGE, "keyboard")));
        assert!(rejected(&ready.replace("clickable=\"true\"", "clickable=\"false\"")));
        assert!(rejected(&ready.replace("</hierarchy>", &format!(
            r#"<node package="{PACKAGE}" class="android.widget.EditText" bounds="[1,1][200,100]"/></hierarchy>"#))));
        assert!(ready_confirmation(&app_nodes(&ready), false, FOLDER).is_err());
        assert!(!prove_directory(&ready, Some(FOLDER)));
    }

    #[test]
    fn only_an_exact_row_in_the_visible_root_can_start_motion() {
        let xml = format!(r#"<hierarchy>
            <node package="{PACKAGE}" class="androidx.compose.ui.viewinterop.ViewFactoryHolder" bounds="[74,312][1006,433]">
              <node package="{PACKAGE}" class="android.view.View" content-desc="All materials, 1 item" enabled="true" clickable="false" bounds="[74,312][1006,433]"/>
            </node>
            <node package="{PACKAGE}" text="New subpage" bounds="[187,538][417,588]"/>
            <node package="{PACKAGE}" text="New subfolder" bounds="[654,538][902,588]"/>
            <node package="{PACKAGE}" content-desc="Knowledge settings" bounds="[330,634][753,760]"/>
            <node package="{PACKAGE}" text="{FOLDER}" enabled="true" bounds="[205,865][658,914]"/>
        </hierarchy>"#);
        assert!(folder_row(&xml).is_some());
        assert!(folder_row(&xml.replace(FOLDER, &format!("{FOLDER}1"))).is_none());
        assert!(folder_row(&xml.replace("All materials", "Other")).is_none());
        assert!(folder_row(&xml.replace("ViewFactoryHolder", "View")).is_none());
    }

    #[test]
    fn a_page_dialog_cannot_prove_the_parent_or_child_editor() {
        for title in [PARENT_PAGE, CHILD_PAGE] {
            let page = dialog(title, true).replace("新建文件夹", "New page").replace("取消", "Cancel");
            assert!(ready_confirmation(&app_nodes(&page), false, title).is_ok());
            assert!(!active_editor(&page, title));
            let editor = format!(r#"<hierarchy>
                <node package="{PACKAGE}" class="android.widget.EditText" text="{title}" enabled="true" bounds="[53,295][1027,421]"/>
                <node package="{PACKAGE}" content-desc="新建子页面或子文件夹" bounds="[266,560][430,686]"/>
            </hierarchy>"#);
            assert!(active_editor(&editor, title));
            assert!(!active_editor(&editor.replace("EditText", "TextView"), title));
            assert!(!active_editor(&editor.replace(PACKAGE, "keyboard"), title));
        }
    }
}
