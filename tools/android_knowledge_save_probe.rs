// v3.0.2.125 - Send the full physical-key burst in one synchronous Android input command.
// v3.0.2.113 - Compare fresh physical-key timestamps under the unchanged exact burst acceptance.
// v3.0.2.87 - Observe exit UI and independent exact SQLite receipt concurrently, with the original deadline.
// v3.0.2.81 - Share exact body query across live save and stopped-process restart.
// v3.0.2.68 - Verify each title chunk in the focused field before confirmation.
// v3.0.2.65 - Exact body equality and explicit exit observation timing; preserve original deadline.
// v3.0.2.59 - Measure actual storage growth with a fixed-length body and durable receipts.
// v3.0.2.46 - Disambiguate toolbar exit, app receipt and rendered directory in million-row probe.
// v3.0.2.45 - Require fresh, complete accessibility evidence.
// v3.0.2.44 - Require v9 schema guard and legacy recovery without eager payload header index.
// v3.0.2.37 - Current editor state owns composition, exact selection evidence, same-instant timer comparison.
// v3.0.2.35 - Preserve the baseline and add million-row stress with exact receipts.
// v3.0.2.34 - Consolidate historical safety guards without changing authentication.
// v3.0.2.33 - Share release identity and visible navigation evidence.
// v3.0.2.31 - Bound read-only log collection and preserve strict durable assertions.
// v3.0.2.29 - Use document-end key chord and preserve exact failure evidence.
// v3.0.2.25 - Exercise actual background/resume during body saves.
// v3.0.2.22 - Preserve exact pre-version input evidence and recover from Android share/launcher navigation.
// v3.0.2.18 - Seed 500,000 real authenticated SQLite history rows in place with bounded transactions.
// v3.0.2.16 - Reveal real version count before timing and log independent UI/SQLite receipts.
// v3.0.2.15 - Verify exact sticky authored lines in each durable version and in the actual PNG pixels.
// v3.0.2.15 - Validate stopped-app durable SQLite directly on the emulator without multi-GiB transfers.
// v3.0.2.15 - Scale genuine SQLite history to 100,000 rows without reducing per-row payload or latency gates.
// v3.0.2.15 - Repeated nested-page body edits, real writer contention and immediate durable exit under historical load.
// v3.0.2.15 - Exercise folder-to-child-page persistence under the loaded history and assert actual latency.
// v3.0.2.14 - Exercise a missing-digest history row in a live workspace.
// v3.0.2.9 - Exercise root and nested folder creation after an ordinary page commit.
// v3.0.2.6 - Time real confirmation on a cold preflight after upgrading a large v5 database.
// v3.0.2.5 - Distinguish conservative legacy fallback from healthy current-only fast path.
// v3.0.2.4 - Verify on-disk durability, bounded save latency and optional logcat proof with 7200 history rows.
//! Android API 35 signed-APK acceptance: new knowledge page must persist after restart.
//! The driver runs only against an installed signed APK, never a mocked UI.
#[path = "android_ime_paced_text.rs"]
mod android_ime_paced_text;
use android_ime_paced_text::ImeStableText;
mod android_storage_growth_evidence;
mod android_storage_edit_receipts;
mod android_storage_page_report;
mod android_storage_growth_gate;
mod android_storage_migration_probe;
mod android_probe_root;
mod android_share_cache_listing;
mod android_word_acceptance;
mod android_word_pdf_evidence;

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    thread::{self, sleep, JoinHandle},
    time::Duration,
};
mod android_save_exit_policy;
use android_save_exit_policy::{keyboard_dismissal_recorded, should_send_editor_exit_back};

const PACKAGE: &str = "com.ofairyo.gridtimer";
const ACTIVITY: &str = "com.ofairyo.gridtimer/.MainActivity";
mod android_save_probe_fixture;
mod android_directory_evidence;
mod android_stress_profile;
#[path = "../native/gridtimer_native/tools/android_history_fixture/src/device_sql.rs"]
mod history_fixture_sql;
use history_fixture_sql::{insert_history_sql, verify_history_sql};
use android_directory_evidence::prove_directory;
use android_stress_profile::{ACTIVE, HISTORY_PADDING_BYTES, RECOVERY_BUDGET_SECONDS, SAVE_BUDGET_MS};
use android_save_probe_fixture::{installed_version, SqliteWriter, DATABASE};
// Numeric page titles commit on both Latin and Pinyin keyboards without
// depending on the input method's candidate selection or word boundaries.
const CREATED: &str = "7391804025006002";
const SEED: &str = "7391804025006001";
const CONTENDED: &str = "7391804025006003";
const ROOT_FOLDER: &str = "7391804025006004";
const NESTED_FOLDER: &str = "7391804025006005";
const NESTED_PAGE: &str = "7391804025006006";
// Digits are committed by both Pinyin and Latin IMEs without a composition candidate.
const EDIT_ROUNDS: usize = ACTIVE.edit_rounds;
const BURST_ROUNDS: usize = ACTIVE.burst_rounds;
const EDIT_EXIT_MARKER: &str = "98765432109876543210";
const EDIT_BUDGET_MS: u128 = SAVE_BUDGET_MS;
const HISTORY_ROWS: usize = ACTIVE.history_rows;
const HISTORY_BATCH_ROWS: usize = 10_000;
const PRIMARY_MIRROR: &str =
    "/data/user/0/com.ofairyo.gridtimer/files/state_workspaces/guest/timer_state.json";
const DIAGNOSTIC_LOG: &str = "/data/user/0/com.ofairyo.gridtimer/files/diagnostic_events.log";

#[derive(Clone)]
struct Node {
    label: String,
    description: String,
    resource_id: String,
    package: String,
    enabled: bool,
    clickable: bool,
    scrollable: bool,
    class_name: String,
    bounds: [i32; 4],
}

// These limits guard collection on Linux CI; none is a product latency target.
// Only the history acceptance path opts in. Other probe modes keep their existing transport.
const ORDINARY: Duration = Duration::from_secs(60);
const SEED_BATCH: Duration = Duration::from_secs(5 * 60);
const MANIFEST: Duration = Duration::from_secs(15 * 60);
const FULL_SCAN: Duration = Duration::from_secs(30 * 60);
static HISTORY_TRANSPORT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
thread_local! {
    static STAGE_DEADLINE: std::cell::Cell<Option<std::time::Instant>> = const { std::cell::Cell::new(None) };
}
fn history_transport() -> bool {
    HISTORY_TRANSPORT.load(std::sync::atomic::Ordering::Relaxed)
}
fn host_budget(requested: Duration) -> Result<Duration, String> {
    let remaining = STAGE_DEADLINE.get().map(|at| at.saturating_duration_since(std::time::Instant::now()));
    let budget = remaining.map_or(requested, |time| time.min(requested));
    if budget.is_zero() { Err("History fixture stage deadline elapsed; no command started".into()) }
    else { Ok(budget) }
}

fn stage<T>(root: &Path, name: &str, limit: Duration, work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    use std::{io::Write, time::Instant};
    // Append and flush BEGIN before any device I/O. If the outer job stops, its last
    // unpaired stage is evidence of the interruption, never a successful receipt.
    let mut file = fs::OpenOptions::new().create(true).append(true).open(root.join("history_stages.log"))
        .map_err(|e| format!("Cannot open stage evidence: {e}"))?;
    let mut record = |line: String| -> Result<(), String> {
        eprintln!("{line}");
        writeln!(file, "{line}").and_then(|_| file.flush()).map_err(|e| format!("Cannot write stage evidence: {e}"))
    };
    let started = Instant::now();
    let deadline = started + host_budget(limit)?;
    record(format!("BEGIN {name} limit_ms={}", (deadline - started).as_millis()))?;
    let previous = STAGE_DEADLINE.replace(Some(deadline));
    let result = work();
    STAGE_DEADLINE.set(previous);
    let result = result.and_then(|value| if Instant::now() >= deadline {
        Err(format!("stage exceeded its {} ms host deadline", limit.as_millis()))
    } else { Ok(value) });
    record(format!("END {name} status={} elapsed_ms={}", if result.is_ok() {"ok"} else {"error"}, started.elapsed().as_millis()))?;
    result.map_err(|error| format!("history stage {name}: {error}"))
}

fn adb_for(args: &[&str], limit: Duration) -> Result<Output, String> {
    if history_transport() {
        android_board_adb::platform_output("history probe", "adb", args, host_budget(limit)?, Duration::from_secs(2))
    } else {
        Command::new("adb").args(args).output().map_err(|e| e.to_string())
    }
}
fn adb(args: &[&str]) -> Result<Output, String> { adb_for(args, ORDINARY) }
fn cmd(args: &[&str]) -> Result<String, String> {
    let limit = if args.starts_with(&["shell", "/data/local/tmp/tenrate_history_readback", "--verify-stopped"]) {
        FULL_SCAN
    } else { ORDINARY };
    cmd_for(args, limit)
}
fn cmd_for(args: &[&str], limit: Duration) -> Result<String, String> {
    // Retry only specific read-only evidence operations. Never replay a tap,
    // key event, SQL mutation, log clear or version creation.
    let diagnostic = args.first() == Some(&"logcat") && args.contains(&"-d");
    let attempts = if diagnostic { 3 } else { 1 };
    for attempt in 0..attempts {
        let out = adb_for(args, limit)?;
        if out.status.success() {
            return Ok(String::from_utf8_lossy(&out.stdout).into_owned());
        }
        let error = format!("adb {args:?}: status={} stderr={} stdout_bytes={}",
            out.status, String::from_utf8_lossy(&out.stderr), out.stdout.len());
        if attempt + 1 == attempts { return Err(error); }
        eprintln!("Read-only diagnostic retry: {error}");
        sleep(Duration::from_millis(350 * (attempt as u64 + 1)));
    }
    unreachable!("at least one ADB attempt")
}
// Only the preflight root/UID operations may be retried. Never replay app writes.
fn ensure_emulator_root() -> Result<(), String> {
    android_probe_root::ensure_rooted(|args| {
        if history_transport() {
            let out = adb_for(args, Duration::from_secs(4)).map_err(|e| {
                if e.starts_with("Board ADB deadline") { format!("adb readiness command timed out: {e}") } else { e }
            })?;
            return if out.status.success() { Ok(String::from_utf8_lossy(&out.stdout).into_owned()) }
                else { Err(format!("adb {args:?}: {} {}", out.status, String::from_utf8_lossy(&out.stderr))) };
        }
        use std::process::Stdio;
        let mut child = Command::new("adb").args(args)
            .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
            .map_err(|error| error.to_string())?;
        let started = std::time::Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if started.elapsed() < Duration::from_secs(4) =>
                    sleep(Duration::from_millis(100)),
                Ok(None) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("adb readiness command timed out".into());
                }
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(error.to_string());
                }
            }
        }
        let out = child.wait_with_output().map_err(|error| error.to_string())?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            Err(format!("adb {args:?}: {} {}", out.status, String::from_utf8_lossy(&out.stderr)))
        }
    }, || sleep(Duration::from_secs(1)))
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
            resource_id: attr(head, "resource-id"),
            package: attr(head, "package"),
            enabled: attr(head, "enabled") == "true",
            clickable: attr(head, "clickable") == "true",
            scrollable: attr(head, "scrollable") == "true",
            class_name: attr(head, "class"),
            bounds: [bounds[0], bounds[1], bounds[2], bounds[3]],
        })
    }).collect()
}
mod android_fresh_hierarchy;
#[allow(dead_code)]
mod android_board_adb;
mod android_launcher_overlay;
mod android_functional_foreground;
mod android_launcher_ready;
mod android_storage_launcher_diagnostic;
mod android_knowledge_move_acceptance;
mod android_sticky_integrity;
#[cfg(verify_legacy_cursor)]
mod android_legacy_resume;

fn send_physical_keys(stable: ImeStableText<'_>) -> Result<u128, String> {
    let started = std::time::Instant::now();
    let mut commands = stable.physical_keyevent_commands().peekable();
    while let Some(command) = commands.next() {
        // Each command is a distinct, synchronous physical event. Never retry
        // or repair a missing key: the existing exact UI check must fail closed.
        cmd(&["shell", &command])?;
        if commands.peek().is_some() {
            sleep(Duration::from_millis(12));
        }
    }
    Ok(started.elapsed().as_millis())
}
fn dump() -> Result<String, String> {
    if !history_transport() {
        return android_fresh_hierarchy::fresh_hierarchy(cmd, "/sdcard/knowledge_appearance.xml", 6);
    }
    android_fresh_hierarchy::fresh_hierarchy_while(cmd, "/sdcard/knowledge_appearance.xml", 6,
        |error| !android_board_adb::is_terminal(error) && !error.starts_with("History fixture stage deadline"))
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
fn send_tap(node: &Node) -> Result<(), String> {
    let x = (node.bounds[0] + node.bounds[2]) / 2;
    let y = (node.bounds[1] + node.bounds[3]) / 2;
    cmd(&["shell", "input", "tap", &x.to_string(), &y.to_string()])?;
    Ok(())
}
fn tap(node: &Node) -> Result<(), String> {
    send_tap(node)?;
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
// A very large legacy history may keep the verified startup gate visible
// longer than normal navigation. This is not part of the per-save budget.
// Wait only for the explicit recovery gate; do not bypass authentication.
fn wait_for_workspace_restore() -> Result<(), String> {
    let started = std::time::Instant::now();
    loop {
        let xml = dump()?;
        if !["正在恢复本机数据", "数据准备完成后自动进入工作台", "Restoring local data",
             "The workspace will open when your data is ready"].iter().any(|label| xml.contains(label)) {
            return Ok(());
        }
        if started.elapsed() >= Duration::from_secs(RECOVERY_BUDGET_SECONDS) {
            return Err("Verified workspace recovery still blocked after 600 seconds".into());
        }
        sleep(Duration::from_secs(2));
    }
}

fn directory(root: &Path) -> Result<(), String> {
    wait_for_workspace_restore()?;
    for step in 0..13 {
        clear_system_dialog(root)?;
        let view = dump()?;
        if prove_directory(&view, None) {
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
fn create_page(
    root: &Path,
    page_name: &str,
    before_confirm: impl FnOnce() -> Result<(), String>,
) -> Result<u128, String> {
    create_node(root, page_name, false, false, before_confirm)
}

fn create_folder(root: &Path, title: &str) -> Result<u128, String> {
    create_node(root, title, true, false, || Ok(()))
}

fn visible_app_nodes(xml: &str) -> Vec<Node> {
    elements(xml).into_iter().filter(|n| n.package == PACKAGE &&
        n.bounds[0] < n.bounds[2] && n.bounds[1] < n.bounds[3]).collect()
}

fn unique_label<'a>(nodes: &'a [Node], labels: &[&str]) -> Option<&'a Node> {
    let mut matches = nodes.iter().filter(|n| labels.contains(&n.label.as_str())
        || labels.contains(&n.description.as_str()));
    let node = matches.next()?;
    matches.next().is_none().then_some(node)
}

// Compose exposes the label as a TextView and its enclosing button as the
// clickable node. A disabled button can still have an enabled label.
fn enabled_control<'a>(nodes: &'a [Node], labels: &[&str]) -> Option<&'a Node> {
    let label = unique_label(nodes, labels)?;
    let [l, t, r, b] = label.bounds;
    let control = nodes.iter().filter(|n| n.clickable && n.bounds[0] <= l && n.bounds[1] <= t
        && n.bounds[2] >= r && n.bounds[3] >= b)
        .min_by_key(|n| i64::from(n.bounds[2] - n.bounds[0]) * i64::from(n.bounds[3] - n.bounds[1]))?;
    (control.enabled && label.enabled).then_some(label)
}

fn create_entry(xml: &str, folder: bool) -> Option<Node> {
    if !prove_directory(xml, None) { return None; }
    let labels = if folder { ["新建子文件夹", "New subfolder"] } else { ["新建子页面", "New subpage"] };
    enabled_control(&visible_app_nodes(xml), &labels).cloned()
}

const CONFIRM: &[&str] = &["确定", "Confirm", "OK"];

fn title_field(nodes: &[Node], folder: bool) -> Option<&Node> {
    let titles = if folder { ["新建文件夹", "New folder"] } else { ["新建页面", "New page"] };
    unique_label(nodes, &titles)?;
    unique_label(nodes, CONFIRM)?;
    unique_label(nodes, &["取消", "Cancel"])?;
    let mut edits = nodes.iter().filter(|n| n.class_name.ends_with("EditText"));
    let field = edits.next()?;
    (edits.next().is_none() && field.enabled && field.bounds[2] - field.bounds[0] > 60).then_some(field)
}

fn create_node(
    root: &Path, page_name: &str, folder: bool, measure_receipt: bool,
    before_confirm: impl FnOnce() -> Result<(), String>,
) -> Result<u128, String> {
    let before = dump()?;
    let Some(entry) = create_entry(&before, folder) else {
        capture(root, "03_no_create_action");
        return Err("Expected a unique enabled create control in the current directory".into());
    };
    fs::write(root.join("03_before_create.xml"), before).map_err(|e| e.to_string())?;
    // Both controls open a dialog directly. In particular, 子页面 is a
    // substring of 新建子页面, not evidence of a second menu action.
    send_tap(&entry)?;
    let dialog_started = std::time::Instant::now();
    let edit = loop {
        let view = dump()?;
        if dialog_started.elapsed() >= Duration::from_secs(15) {
            capture(root, "03_page_dialog_not_accessible");
            return Err("New-page title field not accessible after one create action and 15 seconds".into());
        }
        if let Some(edit) = title_field(&visible_app_nodes(&view), folder) {
            capture(root, "03_page_dialog");
            break edit.clone();
        }
        sleep(Duration::from_millis(250));
    };
    tap(&edit)?;
    // Creation is not timed until confirmation. Observe the focused field after
    // each bounded digit chunk, never use Enter to implicitly submit a dialog.
    let focused_title = |view: &str| -> Option<String> {
        let mut fields = view.split("<node ").skip(1)
            .filter_map(|entry| entry.split('>').next())
            .filter(|node| attr(node, "class").ends_with("EditText")
                && attr(node, "focused") == "true");
        let value = attr(fields.next()?, "text");
        if fields.next().is_some() { None } else { Some(value) }
    };
    if focused_title(&dump()?).is_none() {
        capture(root, "04_title_focus_failure");
        return Err("New-page title field did not acquire unique input focus".into());
    }
    let stable = ImeStableText::new(page_name).map_err(str::to_owned)?;
    let mut expected = String::new();
    for (index, chunk) in stable.chunks(4).map_err(str::to_owned)?.enumerate() {
        cmd(&["shell", "input", "text", chunk])?;
        expected.push_str(chunk);
        sleep(Duration::from_millis(120));
        let view = dump()?;
        let observed = focused_title(&view);
        if !stable.exact_prefix(&expected, observed.as_deref()) {
            fs::write(root.join("04_title_input_failure.xml"), &view)
                .map_err(|error| error.to_string())?;
            capture(root, "04_title_input_failure");
            return Err(format!("Page title input integrity failed after chunk {}: expected {:?}, observed {:?}; no retry or confirmation attempted",
                index + 1, expected, observed));
        }
    }
    capture(root, "04_title_entered");
    let title_in_field = |view: &str| elements(view).iter()
        .any(|node| node.class_name.ends_with("EditText") && node.label == page_name);
    let ready = visible_app_nodes(&dump()?);
    if title_field(&ready, folder).map(|field| field.label.as_str()) != Some(page_name) {
        return Err("The IME did not commit the complete page name in the editable field".into());
    }
    let confirmation = enabled_control(&ready, CONFIRM)
        .ok_or("New-page confirmation is missing, ambiguous or disabled")?;
    before_confirm()?;
    let started = std::time::Instant::now();
    send_tap(confirmation)?;
    let mut saved = false;
    let mut tick = 0;
    while if measure_receipt { started.elapsed().as_millis() <= SAVE_BUDGET_MS } else { tick < 28 } {
        let current = dump()?;
        if measure_receipt && started.elapsed().as_millis() > SAVE_BUDGET_MS { break; }
        if !measure_receipt && (tick == 2 || tick == 10) { capture(root, &format!("05_saving_{tick}")); }
        let confirmation_open = title_in_field(&current) && elements(&current).iter()
            .any(|node| ["确定", "Confirm", "OK"].contains(&node.label.as_str()));
        let visible_title = if folder {
            prove_directory(&current, Some(page_name))
        } else {
            elements(&current).into_iter().any(|node| node.package == PACKAGE &&
                (node.label == page_name || node.description == page_name) &&
                node.bounds[2] > node.bounds[0] && node.bounds[3] > node.bounds[1])
        };
        if !confirmation_open && visible_title && !current.contains("正在保存") &&
            !current.contains("等待前序保存") && !current.contains("正在写入本地数据") {
            let container = if folder { "=" } else { "!=" };
            let receipt = format!("SELECT count(*) FROM current_snapshot s, json_each(s.app_data_json,'$.notes') n \
                WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{page_name}' \
                AND coalesce(json_extract(n.value,'$.document.knowledge.properties.__tenrate_container_kind.value'),'') {container} 'folder';");
            // Folder setup in the growth probe also needs an independent durable
            // receipt before it can create a page or begin measuring saves.
            if !(folder || measure_receipt) || read_live_sqlite(&receipt)?.trim() == "1" {
                saved = true;
                break;
            }
        }
        tick += 1;
        sleep(Duration::from_millis(if measure_receipt { 100 } else { 1000 }));
    }
    let elapsed = started.elapsed().as_millis();
    capture(root, "06_after_create");
    if !saved || (measure_receipt && elapsed > SAVE_BUDGET_MS) {
        return Err(format!(
            "Create-node confirmation did not meet its UI and persistence requirements ({} ms)",
            elapsed
        ));
    }
    if cmd(&["shell", "pidof", PACKAGE])?.trim().is_empty() {
        return Err("App process exited after knowledge page creation".into());
    }
    Ok(elapsed)
}

fn has_save_state(xml: &str, state: &str) -> bool {
    xml.split("<node ").any(|node| attr(node.split('>').next().unwrap_or(""), "resource-id").ends_with(state))
}
fn nested_body_query(marker: &str) -> Result<String, String> {
    // Full-body equality, not a substring: an extra, duplicated or reordered
    // character is a failure too. The authored stress body is one text block.
    if marker.is_empty() || !marker.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("Expected a nonempty ASCII numeric body receipt".into());
    }
    Ok(format!(
        "SELECT count(*) FROM current_snapshot s, json_each(s.app_data_json,'$.notes') n WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{NESTED_PAGE}' AND (SELECT count(*) FROM json_each(n.value,'$.document.blocks'))=1 AND EXISTS (SELECT 1 FROM json_each(n.value,'$.document.blocks') b WHERE json_extract(b.value,'$.text')='{marker}');"
    ))
}
fn nested_body_has(marker: &str) -> Result<bool, String> {
    // Evidence must not open a writable SQLite connection or run recovery as a writer.
    // Preserve the exact full-body predicate and original acceptance deadline.
    let statement = nested_body_query(marker)?;
    Ok(read_live_sqlite(&statement)?.trim() == "1")
}
// Evidence only, invoked after a failed timed burst. Hex avoids ambiguity
// from embedded separators, whitespace, or unexpected nonnumeric characters.
// Limit the output to the synthetic page and bounded per-block evidence.
fn nested_exit_body_diagnostic(expected: &str, exact: Result<bool, String>) -> String {
    let expected_hex = expected.bytes().map(|b| format!("{b:02X}")).collect::<String>();
    let statement = format!("SELECT json_array(json_extract(n.value,'$.id'), json_array_length(n.value,'$.document.blocks'), (SELECT json_group_array(json_array(length(CAST(json_extract(b.value,'$.text') AS BLOB)), hex(substr(CAST(json_extract(b.value,'$.text') AS BLOB),1,4096)))) FROM json_each(n.value,'$.document.blocks') b)) FROM current_snapshot s, json_each(s.app_data_json,'$.notes') n WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{NESTED_PAGE}' LIMIT 4;");
    let observed = cmd(&["shell", &format!("sqlite3 -readonly -batch -cmd '.timeout 8000' {DATABASE} \"{statement}\"")]);
    format!("expected_bytes={}\nexpected_hex={}\nexact_after_deadline={exact:?}\nobserved_note_id_block_count_and_body_bytes_hex={observed:?}\n", expected.len(), expected_hex)
}
fn exact_nested_body_visible(xml: &str, expected: &str) -> bool {
    let length = expected.encode_utf16().count();
    xml.split("<node ").skip(1).filter_map(|entry| entry.split('>').next()).any(|node| {
        attr(node, "class").ends_with("EditText")
            && attr(node, "resource-id").contains("document_body_cursor_")
            && attr(node, "resource-id").ends_with(&format!("_{length}_committed"))
            && attr(node, "text") == expected
    })
}
// A real text-field selection receipt is independent of saved-state receipts.
// Do not start a timed append while the IME still owns a stale selection.
fn append_caret_proven(xml: &str, expected: &str) -> bool {
    let length = expected.encode_utf16().count();
    let tag = format!("document_body_cursor_{length}_{length}_{length}_committed");
    xml.split("<node ").skip(1).filter_map(|entry| entry.split('>').next()).any(|node| {
        attr(node, "class").ends_with("EditText")
            && attr(node, "focused") == "true"
            && attr(node, "resource-id").ends_with(&tag)
            && (expected.is_empty() || attr(node, "text") == expected)
    })
}

fn ensure_append_caret(root: &Path, expected: &str, label: &str) -> Result<(), String> {
    let mut xml = dump()?;
    if append_caret_proven(&xml, expected) { return Ok(()); }
    let mut fields: Vec<Node> = elements(&xml).into_iter().filter(|n|
        n.class_name.ends_with("EditText") && n.bounds[2] - n.bounds[0] > 80).collect();
    fields.sort_by_key(|n| n.bounds[1]);
    if fields.len() < 2 { return Err("Body not visible for real cursor positioning".into()); }
    tap(fields.last().unwrap())?;
    cmd(&["shell", "input", "keycombination", "KEYCODE_CTRL_LEFT", "KEYCODE_MOVE_END"])?;
    for attempt in 0..=3 {
        xml = dump()?;
        if append_caret_proven(&xml, expected) { return Ok(()); }
        if attempt == 3 { break; }
        // No replacement, paste or extra characters. Each pass is bounded by
        // the existing source length; an actual selection receipt is mandatory.
        let mut keys = vec!["shell", "input", "keyevent", "KEYCODE_MOVE_END"];
        keys.extend(std::iter::repeat("KEYCODE_DPAD_RIGHT").take(expected.encode_utf16().count() + 1));
        cmd(&keys)?;
        sleep(Duration::from_millis(200));
    }
    fs::write(root.join(format!("cursor_{label}_not_proven.xml")), &xml).map_err(|e| e.to_string())?;
    capture(root, &format!("cursor_{label}_not_proven"));
    Err(format!("Body cursor not confirmed at exact append position before {label}; no input or save attempted"))
}

fn edit_nested_page(root: &Path) -> Result<(), String> {
    let view = dump()?;
    let mut fields: Vec<Node> = elements(&view).into_iter().filter(|n|
        n.class_name.ends_with("EditText") && n.bounds[2] - n.bounds[0] > 80).collect();
    fields.sort_by_key(|n| n.bounds[1]);
    let body = fields.last().ok_or("Nested page body not editable")?;
    if fields.len() < 2 { return Err("Nested page only exposes title, not body".into()); }
    tap(body)?;
    let mut measurements = String::from("round,elapsed_ms,writer_contention,background_resume\n");
    let mut expected = String::new();
    for round in 0..EDIT_ROUNDS {
        ensure_append_caret(root, &expected, &format!("round_{round}"))?;
        let marker = format!("817{round:02}629");
        expected.push_str(&marker);
        let writer = if round % 4 == 1 { Some(hold_sqlite_writer()?) } else { None };
        let started = std::time::Instant::now();
        let lifecycle_round = round % 4 == 2;
        if lifecycle_round {
            // Reproduce the device report: leave the app immediately after
            // actual typing, then return before the save receipt is observed.
            cmd(&["shell", &format!("input text {marker} && input keyevent 3")])?;
            sleep(Duration::from_secs(1));
            cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
        } else {
            cmd(&["shell", "input", "text", &marker])?;
        }
        if let Some(writer) = writer {
            writer.join().map_err(|_| "Body writer thread panicked")??;
        }
        let mut saved = false;
        while started.elapsed().as_millis() < EDIT_BUDGET_MS {
            let ui = dump()?;
            if exact_nested_body_visible(&ui, &expected) && has_save_state(&ui, "document_save_local_saved")
                && nested_body_has(&expected)? {
                saved = true;
                break;
            }
            sleep(Duration::from_millis(120));
        }
        let elapsed = started.elapsed().as_millis();
        measurements.push_str(&format!("{round},{elapsed},{},{lifecycle_round}\n", round % 4 == 1));
        fs::write(root.join("body_save_stress.csv"), &measurements).map_err(|e| e.to_string())?;
        if !saved || elapsed > EDIT_BUDGET_MS {
            capture(root, &format!("body_save_timeout_{round}"));
            // Diagnostic capture happens only after the original deadline.
            // Never repair input or reinterpret a reordered body as a pass.
            if let Ok(xml) = dump() {
                let mut fields: Vec<Node> = elements(&xml).into_iter().filter(|n|
                    n.class_name.ends_with("EditText") && n.bounds[2] - n.bounds[0] > 80).collect();
                fields.sort_by_key(|n| n.bounds[1]);
                let observed = fields.last().map(|n| n.label.as_str()).unwrap_or("");
                let visible_saved = has_save_state(&xml, "document_save_local_saved");
                let expected_durable = nested_body_has(&expected).unwrap_or(false);
                fs::write(root.join(format!("body_save_failure_comparison_{round}.txt")),
                    format!("expected={expected:?}\nobserved={observed:?}\nvisible_saved={visible_saved}\nexpected_durable={expected_durable}\n")).map_err(|e|e.to_string())?;
                if visible_saved && !observed.is_empty() && observed != expected && !expected_durable {
                    return Err(format!("Nested page body round {round} failed exact input order despite visible saved receipt; expected {expected:?}, observed {observed:?}; {elapsed}ms (not a proven write timeout)"));
                }
            }
            return Err(format!("Nested page body save round {round} exceeded {EDIT_BUDGET_MS}ms: {elapsed}ms; UI and SQLite receipt required"));
        }
        if lifecycle_round {
            // The next round must obtain a new real selection receipt after
            // returning from background. Never assume coordinate taps mean end.
            ensure_append_caret(root, &expected, &format!("resume_{round}"))?;
        }
    }
    ensure_append_caret(root, &expected, "burst")?;
    // Send every authored marker as a separately acknowledged physical key.
    // There is no autosave wait between markers.
    let mut burst = (0..BURST_ROUNDS).map(|i| format!("943{i:02}")).collect::<String>();
    let burst_digits = burst.len();
    burst.push_str(EDIT_EXIT_MARKER);
    // Preserve the immediate final edit/Back sequence: clear the diagnostic
    // buffer BEFORE the burst, never between the final key and Back.
    cmd(&["logcat", "-c"])?;
    let injection_ms = send_physical_keys(
        ImeStableText::new(&burst).map_err(str::to_owned)?
    )?;
    let started = std::time::Instant::now();
    // The toolbar is hidden while the IME is visible. Back first dismisses
    // the keyboard; never reuse a coordinate captured before the long edit.
    cmd(&["shell", "input", "keyevent", "4"])?;
    // Do not guess when the asynchronous IME dismissal has finished. Sending
    // the only editor-exit Back before this app receipt can consume it as a
    // second keyboard dismissal and leave the editor open. Read-only log
    // polling remains inside the original eight-second wall-clock budget.
    loop {
        let trace = cmd(&["logcat", "-d", "-s", "NoteSaveLatency:I"])?;
        if keyboard_dismissal_recorded(&trace) { break; }
        if started.elapsed() >= Duration::from_millis(1_500) {
            return Err("Keyboard dismissal was not confirmed before editor exit".into());
        }
        sleep(Duration::from_millis(50));
    }
    let mut exited = false;
    let mut back_sent = false;
    let exit_expected = format!("{expected}{burst}");
    let mut observations = String::from("elapsed_ms,parent,editor,back_sent,ui_read_ms,sqlite_read_ms,durable,saving\n");
    while started.elapsed().as_millis() < EDIT_BUDGET_MS {
        let ui_started = std::time::Instant::now();
        // Once the real second Back has been sent, observe both independent
        // receipts in parallel. A SQLite result alone cannot prove navigation,
        // and a directory alone cannot prove the exact persisted body.
        let (ui, ui_read_ms, parallel_sql) = if back_sent {
            thread::scope(|scope| -> Result<_, String> {
                let reader = scope.spawn(|| {
                    let sql_started = std::time::Instant::now();
                    let result = nested_body_has(&exit_expected);
                    (result, sql_started.elapsed().as_millis())
                });
                let ui = dump();
                let ui_ms = ui_started.elapsed().as_millis();
                let sql = reader.join().map_err(|_| "Exit SQLite observer panicked".to_owned())?;
                Ok((ui?, ui_ms, Some(sql)))
            })?
        } else {
            let ui = dump()?;
            (ui, ui_started.elapsed().as_millis(), None)
        };
        let is_parent = prove_directory(&ui, Some(NESTED_FOLDER));
        let editor = ui.contains("document_body_cursor_");
        if should_send_editor_exit_back(is_parent, editor, back_sent) {
            // Send exactly one real editor exit, never replay on read failure.
            cmd(&["shell", "input", "keyevent", "4"])?;
            back_sent = true;
            observations.push_str(&format!("{},{is_parent},{editor},{back_sent},{ui_read_ms},0,not_checked,{}\n", started.elapsed().as_millis(), has_save_state(&ui, "document_save_saving")));
            // Fresh UI and SQLite evidence can begin immediately.
            continue;
        }
        let (durable, sql_read_ms) = match parallel_sql {
            Some((result, elapsed)) => (result?, elapsed),
            None if is_parent => {
                let sql_started = std::time::Instant::now();
                (nested_body_has(&exit_expected)?, sql_started.elapsed().as_millis())
            }
            None => (false, 0),
        };
        let saving = has_save_state(&ui, "document_save_saving");
        let verified = is_parent && !saving && durable;
        observations.push_str(&format!("{},{is_parent},{editor},{back_sent},{ui_read_ms},{sql_read_ms},{durable},{saving}\n", started.elapsed().as_millis()));
        if verified {
            exited = true;
            break;
        }
        sleep(Duration::from_millis(120));
    }
    let elapsed = started.elapsed().as_millis();
    fs::write(root.join("body_exit_save_ms.txt"), format!("{elapsed}\n")).map_err(|e| e.to_string())?;
    let injection_evidence = format!("mode=single_physical_keyevent_batch\nrounds={}\nattempted_burst_digits={}\nfinal_marker_digits={}\ninjection_ms={}\nexpected_total_digits={}\n",
        BURST_ROUNDS, burst_digits, EDIT_EXIT_MARKER.len(),
        injection_ms, exit_expected.len());
    println!("Nested exit injection evidence:\n{injection_evidence}");
    fs::write(root.join("body_exit_injection.txt"), injection_evidence).map_err(|e| e.to_string())?;
    fs::write(root.join("body_exit_observations.csv"), &observations).map_err(|e| e.to_string())?;
    // Emit the actual observer timing on failure, not just a final timeout.
    // This is outside the measured interval and cannot change acceptance.
    if !exited || elapsed > EDIT_BUDGET_MS {
        eprintln!("Nested exit independent observations:\n{observations}");
    }
    // Gather independent app-side timing AFTER the original wall-clock
    // measurement. Neither log retrieval nor diagnostics can turn failure
    // into success or extend the original 8-second deadline.
    let trace = cmd(&["logcat", "-d", "-s", "NoteSaveLatency:I"]);
    let trace = trace.unwrap_or_else(|error| format!("Exit diagnostic unavailable: {error}"));
    fs::write(root.join("body_exit_receipt_trace.txt"), &trace).map_err(|e| e.to_string())?;
    for line in trace.lines().filter(|line| line.contains("phase=document_exit_") || line.contains("phase=document_keyboard_dismissed")) {
        println!("Nested exit app evidence: {line}");
    }
    if !exited || elapsed > EDIT_BUDGET_MS {
        // The measured deadline is already closed. Only inspect the uniquely
        // named synthetic fixture; no additional input, wait or repair can pass.
        // Read system dispatch evidence after the deadline. Neither this
        // log nor a successful shell exit constitutes an input receipt.
        let dispatch = cmd(&["logcat", "-d", "-s", "InputDispatcher:W", "InputManager:W", "InputManagerService:W"])
            .unwrap_or_else(|error| format!("Input dispatch diagnostic unavailable: {error}"));
        fs::write(root.join("body_exit_input_dispatch.txt"), &dispatch).map_err(|e| e.to_string())?;
        let exact = nested_body_has(&exit_expected);
        let comparison = nested_exit_body_diagnostic(&exit_expected, exact);
        eprintln!("Nested exit failure comparison:\n{comparison}");
        fs::write(root.join("body_exit_failure_comparison.txt"), comparison)
            .map_err(|e| e.to_string())?;
        capture(root, "body_exit_save_timeout");
        return Err(format!("Immediate nested body exit not durable within {EDIT_BUDGET_MS}ms: {elapsed}ms"));
    }
    capture(root, "nested_body_stress_committed");
    Ok(())
}

fn persisted_after_restart(root: &Path, page_name: &str) -> Result<(usize, usize), String> {
    // A visible "Saved" label is not proof: read the authoritative SQLite
    // snapshot after process death, including its WAL, before reopening the UI.
    require_stopped_app()?;
    let escaped = page_name.replace('\'', "''");
    let matches = stopped_sqlite(&format!(
        "SELECT COUNT(DISTINCT json_extract(note.value, '$.title')) FROM current_snapshot AS s,
         json_each(s.app_data_json, '$.notes') AS note WHERE s.workspace_key='guest'
         AND json_extract(note.value, '$.title') IN ('{escaped}', '{CONTENDED}');"
    ))?;
    if matches != "2" {
        return Err(format!("Expected two distinct saved page titles in SQLite after force-stop, found {matches}"));
    }
    // Confirm exactly one typed node per operation and the durable parent ID.
    let folders = stopped_sqlite(&format!(
        "WITH nodes AS (SELECT note.value AS n FROM current_snapshot AS s,
          json_each(s.app_data_json, '$.notes') AS note WHERE s.workspace_key='guest'),
          root AS (SELECT n FROM nodes WHERE json_extract(n,'$.title')='{ROOT_FOLDER}'),
          child AS (SELECT n FROM nodes WHERE json_extract(n,'$.title')='{NESTED_FOLDER}'),
          page AS (SELECT n FROM nodes WHERE json_extract(n,'$.title')='{NESTED_PAGE}')
         SELECT (SELECT count(*) FROM root) || ':' || (SELECT count(*) FROM child) || ':' ||
          (SELECT count(*) FROM page) || ':' ||
          (SELECT count(*) FROM root, child, page WHERE
            coalesce(json_extract(root.n,'$.document.knowledge.parentId'),'')='' AND
            json_extract(child.n,'$.document.knowledge.parentId')=json_extract(root.n,'$.id') AND
            json_extract(page.n,'$.document.knowledge.parentId')=json_extract(child.n,'$.id') AND
            coalesce(json_extract(page.n,'$.document.knowledge.properties.__tenrate_container_kind.value'),'')!='folder' AND
            json_extract(root.n,'$.document.knowledge.properties.__tenrate_container_kind.value')='folder' AND
            json_extract(child.n,'$.document.knowledge.properties.__tenrate_container_kind.value')='folder');"
    ))?;
    if folders != "1:1:1:1" {
        return Err(format!("Folder identity, type or parent was not durably preserved: {folders}"));
    }
    let expected = (0..EDIT_ROUNDS).map(|round| format!("817{round:02}629")).collect::<String>()
        + &(0..BURST_ROUNDS).map(|round| format!("943{round:02}")).collect::<Vec<_>>().concat();
    let all_body = stopped_sqlite(&nested_body_query(&format!("{expected}{EDIT_EXIT_MARKER}"))?)?;
    if all_body.trim() != "1" { return Err("Nested body after restart differs from the complete authored text or block count".into()); }
    let history: usize = stopped_sqlite(
        "SELECT COUNT(*) FROM snapshot_history WHERE workspace_key='guest';")?
        .parse().map_err(|_| "Durable history count is invalid")?;
    fs::write(root.join("durable_history_count.txt"), format!("{history}\n"))
        .map_err(|e| e.to_string())?;
    if history < HISTORY_ROWS {
        return Err(format!("History was unexpectedly removed during saving: {history}"));
    }
    let version = stopped_sqlite("PRAGMA user_version;")?;
    let schema_index = stopped_sqlite("SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name='snapshot_history_schema_v9';")?;
    let header_index = stopped_sqlite("SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name='snapshot_history_header_guard';")?;
    let obsolete = stopped_sqlite("SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name IN ('snapshot_history_schema_guard','snapshot_history_digest_guard','snapshot_history_envelope_guard');")?;
    let chunk_tables = stopped_sqlite("SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('history_chunk_payload','history_chunk_manifest','history_chunk_reference')")?;
    if version != "11" || chunk_tables != "3" || schema_index != "1" || header_index != "0" || obsolete != "0" {
        return Err(format!("Legacy upgrade must install the schema guard without an eager payload header index: version={version}, chunk_tables={chunk_tables}, schema={schema_index}, header={header_index}, obsolete={obsolete}"));
    }
    let packed = packed_legacy_rows()?;
    if packed == 0 || packed >= HISTORY_ROWS {
        return Err(format!("Expected work remaining after partial legacy authentication, got {packed} packed rows"));
    }
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(7));
    directory(root)?;
    for attempt in 0..18 {
        if find(&[page_name])?.is_some() {
            capture(root, "07_persisted_after_restart");
            return Ok((history, packed));
        }
        if attempt == 9 {
            // Reverse scroll once, because the folder can restore a previous offset.
            cmd(&["shell", "input", "swipe", "535", "700", "535", "1700", "400"])?;
        } else {
            swipe()?;
        }
    }
    capture(root, "07_page_not_persisted");
    Err("New knowledge page was not found after app process restart".into())
}

// Independently query the actual on-device SQLite file (including committed WAL)
// with the app stopped. Avoid copying a multi-GiB DB through adb or using app
// APIs for evidence. Read-only mode prevents the verifier from changing data.
fn require_stopped_app() -> Result<(), String> {
    let output = adb(&["shell", "pidof", PACKAGE])?;
    if output.status.success() || !String::from_utf8_lossy(&output.stdout).trim().is_empty() {
        return Err("App process must be stopped before durable SQLite verification".into());
    }
    if output.status.code() != Some(1) {
        return Err(format!("Could not verify stopped app: {}", String::from_utf8_lossy(&output.stderr)));
    }
    Ok(())
}

fn stopped_sqlite(statement: &str) -> Result<String, String> {
    require_stopped_app()?;
    let quote = |value: &str| format!("'{}'", value.replace('\'', "'\\''"));
    let command = format!("sqlite3 -readonly -batch -bail -cmd '.timeout 8000' {} {}",
        quote(DATABASE), quote(statement));
    let result = cmd_for(&["shell", &command], FULL_SCAN)?;
    require_stopped_app()?;
    Ok(result.trim().to_owned())
}

fn packed_legacy_rows() -> Result<usize, String> {
    // The original v5 fixture rows have a valid digest; the separate live
    // fault fixture has neither a digest nor an envelope.
    let state = stopped_sqlite(
        "SELECT COUNT(*) || ':' || COUNT(CASE WHEN storage_encoding=1 AND app_data_json GLOB '!gridtimer-history-v1:*' THEN 1 END) \
         FROM snapshot_history WHERE workspace_key='guest' AND envelope_sha256='' AND sha256<>'';")?;
    let (total, packed) = state.split_once(':').ok_or("Invalid legacy row counts")?;
    if total.parse::<usize>() != Ok(HISTORY_ROWS) {
        return Err(format!("Legacy history was deleted or promoted: expected {HISTORY_ROWS} unsealed rows, got {total}"));
    }
    packed.parse().map_err(|_| "Invalid packed legacy row count".into())
}

const DEVICE_MANIFEST: &str = "/data/local/tmp/tenrate_history_fixture.sqlite";

fn build_history_manifest(sample: &Path, manifest: &Path, rows: usize) -> Result<(), String> {
    let executable = env::current_exe().map_err(|e| e.to_string())?
        .with_file_name(format!("android_history_fixture{}", env::consts::EXE_SUFFIX));
    let output = android_board_adb::platform_output("history manifest generator",
        executable.to_str().ok_or("Fixture generator path is not UTF-8")?,
        &[sample.to_str().ok_or("Sample path is not UTF-8")?, manifest.to_str().ok_or("Manifest path is not UTF-8")?,
          &rows.to_string()], host_budget(MANIFEST)?, Duration::from_secs(2))?;
    if !output.status.success() {
        return Err(format!("Cannot generate independent history digests: {}",
            String::from_utf8_lossy(&output.stderr)));
    }
    Ok(())
}

fn device_manifest_sha256() -> Result<String, String> {
    let output = cmd_for(&["shell", "sha256sum", DEVICE_MANIFEST], MANIFEST)?;
    let mut fields = output.split_whitespace();
    let digest = fields.next().ok_or("Missing device reference digest")?;
    if digest.len() != 64 || !digest.bytes().all(|c| c.is_ascii_hexdigit())
        || fields.next() != Some(DEVICE_MANIFEST) || fields.next().is_some() {
        return Err("Invalid checksum receipt for the device reference manifest".into());
    }
    Ok(digest.to_owned())
}

fn prepare_history_manifest(root: &Path, rows: usize) -> Result<u64, String> {
    let encoded = stage(root, "manifest.read_seed", ORDINARY, || stopped_sqlite(
        "SELECT hex(app_data_json) FROM current_snapshot WHERE workspace_key = 'guest';"))?;
    if encoded.is_empty() || encoded.len() % 2 != 0 {
        return Err("Seed current JSON is empty or has invalid hexadecimal encoding".into());
    }
    let mut payload = Vec::with_capacity(encoded.len() / 2 + HISTORY_PADDING_BYTES);
    for pair in encoded.as_bytes().chunks_exact(2) {
        let digits = std::str::from_utf8(pair).map_err(|error| error.to_string())?;
        payload.push(u8::from_str_radix(digits, 16).map_err(|error| error.to_string())?);
    }
    payload.resize(payload.len() + HISTORY_PADDING_BYTES, b' ');
    let sample = root.join("legacy_history_payload_sample.json");
    fs::write(&sample, &payload).map_err(|e| e.to_string())?;
    let manifest = env::temp_dir().join(format!("tenrate-history-{}.sqlite", std::process::id()));
    // Reserve this path exclusively. A stale or concurrent file is never overwritten.
    fs::File::create_new(&manifest).map_err(|e| e.to_string())?;
    let pushed = stage(root, "manifest.generate", MANIFEST, || build_history_manifest(&sample, &manifest, rows))
        .and_then(|()| stage(root, "manifest.push", MANIFEST, || cmd_for(
            &["push", manifest.to_str().ok_or("History manifest path is not UTF-8")?, DEVICE_MANIFEST], MANIFEST)));
    fs::remove_file(manifest).map_err(|e| e.to_string())?;
    pushed?;
    let bytes = payload.len() as u64 + 20;
    fs::write(root.join("history_payload_bytes.txt"), format!("{bytes}\n")).map_err(|e| e.to_string())?;
    Ok(bytes)
}

// The emulator is rooted only for seeding a true on-disk historical workload.
// Production APK still runs with its normal signature, sandbox and persistence code.
fn seed_history(root: &Path) -> Result<String, String> {
    stage(root, "seed.prepare_all", Duration::from_secs(60 * 60), || seed_history_inner(root, HISTORY_ROWS))
}

fn seed_history_inner(root: &Path, rows: usize) -> Result<String, String> {
    stage(root, "seed.force_stop", ORDINARY, || cmd(&["shell", "am", "force-stop", PACKAGE]))?;
    stage(root, "seed.root_uid", Duration::from_secs(90), ensure_emulator_root)?;
    stage(root, "seed.check_stopped", ORDINARY, require_stopped_app)?;
    let current = stage(root, "seed.current_count", ORDINARY, || stopped_sqlite("SELECT COUNT(*) FROM current_snapshot WHERE workspace_key='guest';"))?;
    if current != "1" {
        return Err(format!("Expected one guest current snapshot before seeding, found {current}"));
    }
    let payload_bytes = prepare_history_manifest(root, rows)?;
    let capacity = stage(root, "seed.free_space", ORDINARY, || cmd(&["shell", "df", "-k", "/data"]))?;
    let available_kib = capacity.lines().last()
        .and_then(|line|line.split_whitespace().nth(3))
        .and_then(|value|value.parse::<u64>().ok()).ok_or("Could not read emulator free space")?;
    // Allow for page/overflow overhead, indexes and bounded batch journals.
    let minimum = payload_bytes.saturating_mul(rows as u64)
        .saturating_mul(3)/2 + 3*1024*1024*1024;
    fs::write(root.join("fixture_storage.txt"),format!("target_rows={rows}\npayload_bytes={payload_bytes}\nminimum_free_bytes={minimum}\n{capacity}"))
        .map_err(|e|e.to_string())?;
    if available_kib.saturating_mul(1024) < minimum {
        return Err(format!("Insufficient emulator disk: need {minimum} bytes; available {} KiB",available_kib));
    }
    // Seed directly on the rooted test emulator. Preserve the original file
    // owner/SELinux label. No multi-GiB pull, push or second database copy.
    let quote = |value: &str| format!("'{}'", value.replace('\'', "'\\''"));
    let write = |statement: &str| -> Result<String,String> {
        require_stopped_app()?;
        let command = format!("sqlite3 -batch -bail -cmd '.timeout 8000' {} {}",quote(DATABASE),quote(statement));
        let result = cmd_for(&["shell",&command], SEED_BATCH)?;
        require_stopped_app()?;
        Ok(result.trim().to_owned())
    };
    stage(root, "seed.checkpoint", SEED_BATCH, || write("PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE;"))?;
    stage(root, "seed.schema", SEED_BATCH, || write(history_fixture_sql::EMPTY_CHUNK_FIXTURE_TO_V5))?;
    let legacy_schema = stage(root, "seed.check_schema", ORDINARY, || stopped_sqlite("SELECT (SELECT user_version FROM pragma_user_version) || ':' || count(*) FROM sqlite_master WHERE name LIKE 'history_chunk_%' OR name LIKE 'history_manifest_%'"))?;
    if legacy_schema != "5:0" { return Err(format!("Fixture is not the original pre-chunk schema: {legacy_schema}")); }
    // Bounded transactions preserve the SQLite identity of every distinct row.
    for first in (1..=rows).step_by(HISTORY_BATCH_ROWS) {
        let last = (first + HISTORY_BATCH_ROWS - 1).min(rows);
        stage(root, &format!("seed.rows.{first}-{last}"), SEED_BATCH, ||
            write(&insert_history_sql(DEVICE_MANIFEST, rows, first, last)))?;
        println!("Seeded historical rows {first}..={last} / {rows}");
    }
    stage(root, "seed.restore_wal", SEED_BATCH, || write("PRAGMA journal_mode=WAL; PRAGMA wal_checkpoint(TRUNCATE);"))?;
    let count: usize = stage(root, "seed.count_all", FULL_SCAN, || stopped_sqlite("SELECT COUNT(*) FROM snapshot_history WHERE workspace_key='guest';"))?
        .parse().map_err(|_| "Could not read seeded history count")?;
    // Compare every persisted byte and digest with its own ordinal. A missing
    // row paired with a duplicate cannot satisfy the distinct-ordinal check.
    let exact = stage(root, "seed.verify_exact", FULL_SCAN, ||
        stopped_sqlite(&verify_history_sql(DEVICE_MANIFEST, rows, payload_bytes)))?;
    if count < rows || exact != format!("{rows}:{rows}") {
        return Err(format!("Historical fixture mismatch: total={count}, exact:distinct={exact}, expected={rows}"));
    }
    // The digest database includes the generated first row ID. Pin the
    // completed reference before launching the app and keep it through restart.
    let manifest_sha = device_manifest_sha256()?;
    fs::write(root.join("reference_manifest.sha256"), &manifest_sha).map_err(|e| e.to_string())?;
    let fixture_bytes = cmd(&["shell","stat","-c","%s",DATABASE])?;
    let capacity = cmd(&["shell","df","-k","/data"])?;
    fs::write(root.join("fixture_storage.txt"),format!("history_rows={count}\nexact_fixture_rows={exact}\npayload_bytes={payload_bytes}\nfixture_bytes={}\n{capacity}",fixture_bytes.trim()))
        .map_err(|e|e.to_string())?;
    fs::write(root.join("fixture_history_count.txt"),format!("{count}\n"))
        .map_err(|e|e.to_string())?;
    println!("Historical fixture: {count} rows, {exact} exact fixture rows, {} bytes",fixture_bytes.trim());
    stage(root, "seed.restore_label", ORDINARY, || cmd(&["shell", "restorecon", DATABASE]))?;
    Ok(manifest_sha)
}

// Count the whole cold recovery, including the launch command, UI settling,
// and positive directory proof. Seeding the stopped test database is setup.
fn timed_seed_recovery(
    root: &Path, launch: impl FnOnce() -> Result<(), String>,
    settle_and_prove: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    stage(root, "seed.recovered_directory", Duration::from_secs(RECOVERY_BUDGET_SECONDS), || {
        stage(root, "seed.relaunch", ORDINARY, launch)?;
        settle_and_prove()
    })
}

fn inspect_preflight_logs(root: &Path) -> Result<&'static str, String> {
    // The signed release often omits Logcat. Use the application's durable
    // diagnostic store to prove which transaction-bound receipt was used.
    // Avoid transferring unrelated main-buffer traffic from a busy emulator.
    // The application diagnostic file remains the authoritative scope proof.
    let log = cmd(&["logcat", "-d", "-b", "main", "-v", "brief", "-s", "NoteSaveLatency:I", "StartupLatency:I", "SQLiteLog:W", "AndroidRuntime:E"])?;
    let matching_logcat = log.lines()
        .filter(|line| line.contains("NoteSaveLatency")
            || line.contains("savePreflight scope"))
        .take(200).collect::<Vec<_>>().join("\n");
    fs::write(root.join("save_logcat_main.txt"), &log).map_err(|e| e.to_string())?;
    fs::write(root.join("save_preflight_logcat.txt"), &matching_logcat)
        .map_err(|e| e.to_string())?;
    let local = root.join("app_diagnostic_events.log");
    let local_str = local.to_str().ok_or("Diagnostic path is not UTF-8")?;
    cmd(&["pull", DIAGNOSTIC_LOG, local_str])?;
    let recorded = fs::read_to_string(&local)
        .map_err(|error| format!("App's durable scope proof unavailable: {error}"))?;
    let last = recorded.lines()
        .filter(|line| line.contains("| category=notes.local_save.preflight | scope="))
        .last().ok_or("No durable Android save-preflight scope was recorded")?;
    fs::write(root.join("last_preflight_scope.txt"), format!("{last}\n"))
        .map_err(|error| error.to_string())?;
    if last.contains("scope=current") {
        Ok("authenticated current-only (application diagnostic confirmed)")
    } else {
        Err(format!("The measured save did not use current-only preflight: {last}"))
    }
}

fn read_live_sqlite(statement: &str) -> Result<String, String> {
    cmd(&["shell", &format!("sqlite3 -readonly -batch -cmd '.timeout 8000' {DATABASE} \"{statement}\"")])
}

fn live_sqlite(statement: &str) -> Result<String, String> {
    cmd(&["shell", &format!("sqlite3 -batch -cmd '.timeout 8000' {DATABASE} \"{statement}\"")])
}

fn insert_history_without_digest() -> Result<i64, String> {
    let id = live_sqlite(
        "INSERT INTO snapshot_history (workspace_key, schema_version, revision, item_count, \
         app_data_json, sha256, envelope_sha256, created_at_epoch_millis) \
         SELECT workspace_key, schema_version, revision, item_count, app_data_json, '', '', \
         updated_at_epoch_millis FROM current_snapshot WHERE workspace_key = 'guest'; \
         SELECT last_insert_rowid();",
    )?.trim().parse().map_err(|_| "Missing history fixture row ID")?;
    if id > 0 { Ok(id) } else { Err("Could not insert history fixture in the open workspace".into()) }
}

fn hold_sqlite_writer() -> Result<JoinHandle<Result<(), String>>, String> {
    let writer = SqliteWriter::acquire()?;
    Ok(thread::spawn(move || {
        sleep(Duration::from_millis(2_000));
        writer.release()
    }))
}

// Run on the same signed APK and 500,000-row SQLite history after the knowledge
// checks. Do not replace the earlier assertions or accept a UI-only receipt.
const STICKY_TITLE: &str = "7391804025006010";
const STICKY_MARKER: &str = "12345678909876543210";
const STICKY_ROUNDS: usize = ACTIVE.sticky_rounds;
const STICKY_BUDGET_MS: u128 = SAVE_BUDGET_MS;

fn sticky_home() -> Result<(), String> {
    wait_for_workspace_restore()?;
    for _ in 0..8 {
        let xml = dump()?;
        if xml.contains("最近便签") && xml.contains("回收站") { return Ok(()); }
        // Sharing is an external Android activity. Back can leave the launcher
        // foreground after a process restart; never keep pressing Back there.
        if xml.contains("package=\"com.google.android.apps.nexuslauncher\"") ||
            xml.contains("package=\"com.android.launcher3\"") {
            cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
            sleep(Duration::from_secs(2));
            wait_for_workspace_restore()?;
            continue;
        }
        if xml.contains("package=\"com.android.intentresolver\"") ||
            xml.contains("package=\"com.android.internal.app\"") {
            cmd(&["shell","input","keyevent","4"])?;
            sleep(Duration::from_millis(700));
            continue;
        }
        if tap_any(&["便签", "Sticky notes", "Quick notes"])? { continue; }
        cmd(&["shell", "input", "keyevent", "4"])?;
        sleep(Duration::from_millis(700));
    }
    Err("Could not reach the sticky note home".into())
}

// Same 240 digits as the original stress payload, now with intentional
// paragraph boundaries, one and two blank lines, and a trailing Enter.
fn sticky_authored_row(index: usize) -> String {
    // Unique line identities catch reordering or substitution, while keeping
    // the same 40-digit width and total 240-digit pressure payload.
    format!("{:02}{}", index+1, &STICKY_MARKER.repeat(2)[2..])
}
fn sticky_authored_body() -> String {
    let mut body = String::new();
    for (index, gap) in [1, 2, 3, 1, 1, 1].into_iter().enumerate() {
        body.push_str(&sticky_authored_row(index));
        body.push_str(&"\n".repeat(gap));
    }
    body
}

// Check the original real input, not a replacement or pasted fixture.
fn sticky_body_text(xml: &str) -> Option<String> {
    elements(xml).into_iter()
        .filter(|node| node.class_name.ends_with("EditText"))
        .map(|node| node.label.replace("&#10;", "\n").replace("&#xA;", "\n")
            .replace("&#xa;", "\n"))
        .find(|text| text.contains(&sticky_authored_row(0)))
}

fn type_sticky_row(row: &str) -> Result<(), String> {
    let stable = ImeStableText::new(row).map_err(str::to_owned)?;
    // Keep the exact authored pressure payload on separate physical key
    // invocations. The row-level UI comparison below remains the authority;
    // never repair or retry missing input.
    send_physical_keys(stable)?;
    sleep(Duration::from_millis(60));
    Ok(())
}

// Compare only the synthetic fixture. Offsets are UTF-8 bytes, zero based.
// Report raw bytes so a missing LF cannot be mistaken for a lost digit.
fn authored_byte_difference(expected: &str, observed: &str) -> String {
    let expected = expected.as_bytes();
    let observed = observed.as_bytes();
    if expected == observed {
        return "first_diff=none".to_owned();
    }
    let prefix = expected.iter().zip(observed).take_while(|(a, b)| a == b).count();
    let suffix = expected[prefix..].iter().rev().zip(observed[prefix..].iter().rev())
        .take_while(|(a, b)| a == b).count();
    let byte_at = |bytes: &[u8]| bytes.get(prefix)
        .map_or_else(|| "end".to_owned(), |byte| format!("0x{byte:02X}"));
    format!("first_diff_offset={prefix} expected_byte={} observed_byte={} unchanged_suffix_bytes={suffix}",
        byte_at(expected), byte_at(observed))
}

#[test]
fn sticky_fixture_reports_lost_fifth_line_break_not_a_digit() {
    let authored = sticky_authored_body();
    let first_five = authored.split_inclusive('\n').take(8).collect::<String>();
    assert_eq!(first_five.len(), 208);
    assert_eq!(authored_byte_difference(&first_five, first_five.strip_suffix('\n').unwrap()),
        "first_diff_offset=207 expected_byte=0x0A observed_byte=end unchanged_suffix_bytes=0");
    assert_eq!(authored_byte_difference("12\n34", "1\n34"),
        "first_diff_offset=1 expected_byte=0x32 observed_byte=0x0A unchanged_suffix_bytes=3");
    assert_eq!(authored_byte_difference("短", "短"), "first_diff=none");
    assert_eq!(authored_byte_difference("短", "矮"),
        "first_diff_offset=2 expected_byte=0xAD observed_byte=0xAE unchanged_suffix_bytes=0");
}

fn verify_sticky_body_progress(evidence: &Path, row_index: usize, expected: &str) -> Result<(), String> {
    // A key event updates editor state synchronously, while the accessibility
    // snapshot can publish one frame later. Observe that same input without
    // sending, repairing or retrying any key.
    let started = std::time::Instant::now();
    let mut observations = 0;
    let (xml, observed) = loop {
        let xml = dump()?;
        let observed = sticky_body_text(&xml).unwrap_or_default();
        observations += 1;
        if observed == expected || started.elapsed() >= Duration::from_secs(2) {
            break (xml, observed);
        }
        sleep(Duration::from_millis(80));
    };
    fs::write(evidence.join(format!("authored_input_row_{:02}.xml", row_index + 1)), &xml)
        .map_err(|error| error.to_string())?;
    fs::write(evidence.join(format!("authored_input_row_{:02}_comparison.txt", row_index + 1)),
        format!("expected_bytes={} observed_bytes={} observations={} elapsed_ms={}\n{}\nexpected={expected:?}\nobserved={observed:?}\n",
            expected.len(), observed.len(), observations, started.elapsed().as_millis(),
            authored_byte_difference(expected, &observed)))
        .map_err(|error| error.to_string())?;
    if observed != expected {
        capture(evidence, "authored_input_row_failure");
        return Err(format!("Sticky input integrity failed after row {} before version creation: expected {} bytes, observed {} bytes ({}); no repair or version timing attempted",
            row_index + 1, expected.len(), observed.len(), authored_byte_difference(expected, &observed)));
    }
    Ok(())
}

// Check the original real input, not a replacement or pasted fixture.
fn verify_sticky_authored_input(evidence: &Path, xml: &str) -> Result<(), String> {
    let expected = sticky_authored_body();
    let observed = sticky_body_text(xml).unwrap_or_default();
    fs::write(evidence.join("authored_input.xml"), xml).map_err(|error| error.to_string())?;
    fs::write(evidence.join("authored_input_comparison.txt"),
        format!("expected_bytes={} observed_bytes={}\n{}\nexpected={expected:?}\nobserved={observed:?}\n",
            expected.len(), observed.len(), authored_byte_difference(&expected, &observed))).map_err(|error| error.to_string())?;
    if observed != expected {
        capture(evidence, "authored_input_failure");
        return Err(format!("Sticky input integrity failed before version creation: expected {} bytes, observed {} bytes ({}); no repair or version timing attempted",
            expected.len(), observed.len(), authored_byte_difference(&expected, &observed)));
    }
    Ok(())
}

// Long authored notes can leave the LazyColumn scrolled when the IME closes.
// The version action may be visible while its count is above the viewport.
// Reveal the real count before starting the latency clock; never substitute
// a database-only receipt or relax the eight-second operation deadline.
fn reveal_sticky_version_bar(expected: usize) -> Result<String, String> {
    let label = if expected == 1 { "第 1 版".to_owned() }
        else { format!("版本 {expected} / {expected}") };
    for attempt in 0..4 {
        let xml = dump()?;
        if xml.contains(&label) && xml.contains("下一个版本") { return Ok(xml); }
        if attempt < 3 {
            cmd(&["shell","input","swipe","535","760","535","1560","350"])?;
            sleep(Duration::from_millis(250));
        }
    }
    Err(format!("Could not reveal actual version header: {label}"))
}

fn sticky_stack(expected: usize) -> Result<bool, String> {
    // Numeric fixture, so literal LF is the only SQL escaping needed; hex
    // comparison avoids shell newline or JSON escaping ambiguities.
    let authored_hex = sticky_authored_body().as_bytes().iter()
        .map(|b| format!("{b:02X}")).collect::<String>();
    let result = live_sqlite(&format!(
        "SELECT count(*) FROM current_snapshot s, json_each(s.app_data_json,'$.notes') n \
         WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{STICKY_TITLE}' \
         AND json_extract(n.value,'$.kind')='STICKY' \
         AND hex(json_extract(n.value,'$.document.blocks[0].text'))='{authored_hex}' \
         AND json_array_length(n.value,'$.versions')={expected} \
         AND (SELECT count(DISTINCT json_extract(v.value,'$.id')) FROM json_each(n.value,'$.versions') v)={expected} \
         AND (SELECT count(*) FROM json_each(n.value,'$.versions') v \
           WHERE json_extract(v.value,'$.isLatest')=1 AND json_extract(v.value,'$.id')=json_extract(n.value,'$.latestVersionId'))=1 \
         AND (SELECT count(*) FROM json_each(n.value,'$.versions') v \
           WHERE hex(json_extract(v.value,'$.document.blocks[0].text'))='{authored_hex}')={expected};"
    ))?;
    Ok(result.trim()=="1")
}

fn sticky_export_newlines(evidence: &Path) -> Result<String, String> {
    // Actual Android share action, not a synthetic bitmap.
    let previous = android_share_cache_listing::images(cmd)?;
    if !tap_any(&["更多","More"])? || !tap_any(&["分享","Share"])? ||
        !tap_any(&["分享长图","Share long image"])? {
        capture(evidence,"sticky_share_menu_missing");
        return Err("Could not reach real sticky share image action".into());
    }
    let png = evidence.join("sticky_authored_newlines.png");
    let mut complete = false;
    for _ in 0..40 {
        let current = android_share_cache_listing::images(cmd)?;
        if let Some(path) = current.lines().find(|path| !previous.lines().any(|old| old==*path)) {
            let image = adb(&["exec-out","cat",path])?;
            if image.status.success() && image.stdout.starts_with(b"\x89PNG\r\n\x1a\n") &&
                image.stdout.ends_with(b"IEND\xaeB\x60\x82") {
                fs::write(&png,image.stdout).map_err(|e|e.to_string())?;
                complete=true;
                break;
            }
        }
        sleep(Duration::from_millis(500));
    }
    if !complete { return Err("Sticky share PNG did not complete".into()); }
    capture(evidence,"sticky_share_sheet");
    let image=Command::new("convert").arg(&png)
        .args(["-colorspace","Gray","-depth","8","pgm:-"]).output().map_err(|e|e.to_string())?;
    let mut fields=image.stdout.splitn(4,|&byte|byte==b'\n');
    let header=fields.next();
    let width:usize=fields.next().and_then(|v|std::str::from_utf8(v).ok()?.split_whitespace().next()?.parse().ok())
        .ok_or("Sticky PNG width unavailable")?;
    let depth=fields.next();
    let pixels=fields.next().unwrap_or_default();
    if !image.status.success() || header!=Some(b"P5") || depth!=Some(b"255") ||
        width<20 || pixels.is_empty() || pixels.len()%width!=0 {
        return Err("Could not decode sticky share PNG".into());
    }
    let mut bands:Vec<(usize,usize)>=Vec::new();
    for (y,row) in pixels.chunks_exact(width).enumerate() {
        let content=&row[width/20..width*19/20];
        if content.iter().filter(|&&v|v<160).take(8).count()<8 { continue; }
        match bands.last_mut() {
            Some((_,bottom)) if y<=*bottom+3=>*bottom=y,
            _=>bands.push((y,y)),
        }
    }
    // Title and timestamp precede the six equal-width numeric rows.
    let rows=bands.get(2..8).ok_or_else(||format!("Missing authored rows in PNG: {bands:?}"))?;
    let gaps:Vec<usize>=rows.windows(2).map(|w|w[1].0-w[0].0).collect();
    let ordinary=gaps[0];
    if ordinary==0 || gaps[1]*10<ordinary*17 || gaps[1]*10>ordinary*23 ||
        gaps[2]*10<ordinary*27 || gaps[2]*10>ordinary*33 ||
        gaps[3]*10<ordinary*9 || gaps[3]*10>ordinary*11 ||
        gaps[4]*10<ordinary*9 || gaps[4]*10>ordinary*11 {
        return Err(format!("Sticky exported lines or blank paragraphs were collapsed: {gaps:?}; bands={bands:?}"));
    }
    fs::write(evidence.join("sticky_share_line_gaps.txt"),format!("{gaps:?}\n")).map_err(|e|e.to_string())?;
    Ok(format!("PASS: real sticky PNG preserves six authored rows and blank-line spacing, measured row gaps {gaps:?} px after durable version creation and restart."))
}

// The editor omits SimpleNoteVersionBar while the IME inset is nonzero.
// Require the real first-version control AND a hidden IME, never a previous
// hierarchy, approximate text match, or the placeholder on an empty field.
fn blank_version_action(xml: &str, title: &str, ime: &str) -> Result<Node, &'static str> {
    let nodes = visible_app_nodes(xml);
    let mut fields: Vec<_> = nodes.iter().filter(|n| n.class_name.ends_with("EditText")).collect();
    fields.sort_by_key(|n| n.bounds[1]);
    let [heading, body] = fields.as_slice() else { return Err("editor-fields"); };
    if !heading.enabled || heading.label != title || heading.bounds[3] > body.bounds[1] {
        return Err("fixture-title");
    }
    if !body.enabled || body.label.replace("&#10;", "\n").replace("&#xA;", "\n")
        .replace("&#xa;", "\n").as_bytes() != b"\n\n\n" {
        return Err("body-not-0A0A0A");
    }
    // Accept exactly one positive hidden-state receipt. Missing or conflicting
    // state cannot be inferred from a missing keyboard accessibility node.
    if ime.trim() != "mInputShown=false" { return Err("ime-not-proven-hidden"); }
    let header = unique_label(&nodes, &["第 1 版", "Version 1"]).ok_or("first-version")?;
    let action = enabled_control(&nodes, &["下一个版本", "Next version"]).ok_or("enabled-next-version")?;
    if !header.enabled || header.bounds[3] > action.bounds[1] || action.bounds[3] > heading.bounds[1] {
        return Err("version-bar-layout");
    }
    Ok(action.clone())
}

fn await_blank_version(evidence: &Path, title: &str) -> Result<Node, String> {
    use std::time::Instant;
    const GRACE: Duration = Duration::from_millis(200);
    let start = Instant::now();
    let deadline = start + Duration::from_secs(8);
    let read = |args: &[&str]| {
        let remaining = deadline.saturating_duration_since(Instant::now()).checked_sub(GRACE)
            .filter(|span| !span.is_zero()).ok_or("Blank-body pre-tap deadline reached")?;
        let out = android_board_adb::output_with_limits("blank-body pre-tap", args, remaining, GRACE)?;
        String::from_utf8(out.stdout).map_err(|_| "Invalid blank-body observation".to_owned())
    };
    // Only observe after the single Back. Never replay a key, swipe, or tap.
    let mut trace = String::new();
    sleep(Duration::from_millis(600));
    while Instant::now() < deadline {
        let xml = android_fresh_hierarchy::fresh_hierarchy_while(read, "/sdcard/knowledge_appearance.xml",
            6, |error| !android_board_adb::is_terminal(error)
                && deadline.saturating_duration_since(Instant::now()) > Duration::from_millis(800))?;
        let ime = read(&["shell", "dumpsys input_method | grep '^[[:space:]]*mInputShown='"])?;
        let action = blank_version_action(&xml, title, &ime);
        let state = match ime.trim() {
            "mInputShown=false" => "hidden", "mInputShown=true" => "shown", _ => "unknown",
        };
        trace.push_str(&format!("elapsed_ms={} ime={state} check={}\n", start.elapsed().as_millis(),
            action.as_ref().err().copied().unwrap_or("exact-0A0A0A-enabled-v1")));
        fs::write(evidence.join("blank_body_pre_tap.txt"), &trace).map_err(|e| e.to_string())?;
        if let Ok(action) = action {
            fs::write(evidence.join("blank_body_pre_tap.xml"), xml).map_err(|e| e.to_string())?;
            if Instant::now() < deadline { return Ok(action); }
            break;
        }
        sleep(Duration::from_millis(150).min(deadline.saturating_duration_since(Instant::now())));
    }
    Err("Blank-body version create action unavailable before pre-tap deadline".into())
}

#[cfg(test)]
#[test]
fn blank_version_requires_same_frame_exact_input_hidden_ime_and_first_control() {
    let title = "7391804025006011";
    let hidden = "      mInputShown=false\r\n";
    let fields = format!(r#"<node package="{PACKAGE}" class="android.widget.EditText" enabled="true" text="{title}" bounds="[79,845][1001,971]"/>
        <node package="{PACKAGE}" class="android.widget.EditText" enabled="true" text="&#10;&#10;&#10;" bounds="[79,1026][1001,1321]"/>"#);
    let bar = format!(r#"<node package="{PACKAGE}" enabled="true" text="第 1 版" bounds="[69,490][189,546]"/>
        <node package="{PACKAGE}" clickable="true" enabled="true" bounds="[69,624][1011,761]">
        <node package="{PACKAGE}" enabled="true" text="下一个版本" bounds="[479,667][665,719]"/></node>"#);
    // API 36 job 152121026560: exact body but no version bar while IME open.
    assert!(blank_version_action(&fields, title, "mInputShown=true").is_err());
    assert!(blank_version_action(&fields, title, hidden).is_err());
    let ready = format!("{bar}{fields}");
    assert_eq!(blank_version_action(&ready, title, hidden).unwrap().bounds, [479,667,665,719]);
    for ime in ["", "mInputShown=true", "mInputShown=false\nmInputShown=true", "mInputShown=false?"] {
        assert!(blank_version_action(&ready, title, ime).is_err());
    }
    for xml in [
        ready.replace(title, STICKY_TITLE), ready.replacen("&#10;", "", 1),
        ready.replacen("&#10;", " &#10;", 1), ready.replacen("&#10;", "&#13;&#10;", 1),
        ready.replace("第 1 版", "版本 2 / 2"), ready.replace("下一个版本", "基于此版本创建新版本"),
        ready.replace(r#"clickable="true" enabled="true""#, r#"clickable="true" enabled="false""#),
        ready.replace(PACKAGE, "other"), format!("{bar}{ready}"), format!("{ready}{fields}"),
    ] { assert!(blank_version_action(&xml, title, hidden).is_err()); }
}

// A titled sticky note containing only Enter presses is a real persisted
// note, not an empty abandoned draft. Verify both versions byte-for-byte.
fn sticky_blank_body(root: &Path) -> Result<(), String> {
    const TITLE: &str = "7391804025006011";
    let evidence = root.join("sticky_blank_body");
    fs::create_dir_all(&evidence).map_err(|e|e.to_string())?;
    cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(7));
    sticky_home()?;
    if !tap_any(&["新建","New"])? { return Err("Blank-body sticky create action missing".into()); }
    let mut fields: Vec<Node> = elements(&dump()?).into_iter().filter(|n|
        n.class_name.ends_with("EditText") && n.bounds[2]>n.bounds[0] && n.bounds[3]>n.bounds[1]).collect();
    fields.sort_by_key(|n|n.bounds[1]);
    if fields.len()<2 { capture(&evidence,"missing_editor_fields"); return Err("Blank-body editor not available".into()); }
    tap(&fields[0])?;
    cmd(&["shell","input","text",TITLE])?;
    let body = elements(&dump()?).into_iter().filter(|n|n.class_name.ends_with("EditText")
        && n.bounds[2]>n.bounds[0] && n.bounds[3]>n.bounds[1]).max_by_key(|n|n.bounds[1])
        .ok_or("Blank-body sticky body unavailable")?;
    tap(&body)?;
    for _ in 0..3 { cmd(&["shell","input","keyevent","KEYCODE_ENTER"])?; }
    cmd(&["shell","input","keyevent","4"])?;
    let action = await_blank_version(&evidence, TITLE)?;
    let query = format!(
        "SELECT count(*) FROM current_snapshot s, json_each(s.app_data_json,'$.notes') n \
         WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{TITLE}' \
         AND hex(json_extract(n.value,'$.document.blocks[0].text'))='0A0A0A' \
         AND json_array_length(n.value,'$.versions')=2 \
         AND (SELECT count(*) FROM json_each(n.value,'$.versions') v \
           WHERE hex(json_extract(v.value,'$.document.blocks[0].text'))='0A0A0A')=2;"
    );
    let started = std::time::Instant::now();
    send_tap(&action)?;
    let mut confirmed = false;
    while started.elapsed().as_millis() <= STICKY_BUDGET_MS {
        let ui = dump()?;
        if ui.contains("版本 2 / 2") && !ui.contains("正在创建新版本") && live_sqlite(&query)?.trim()=="1" {
            confirmed = true;
            break;
        }
        sleep(Duration::from_millis(150));
    }
    if !confirmed || started.elapsed().as_millis()>STICKY_BUDGET_MS {
        capture(&evidence,"blank_body_failure");
        // Read the exact same synthetic note only after the deadline fails.
        // Bounded byte evidence distinguishes dropped input from a missing
        // version or a slow receipt, without another keypress or write.
        let body_receipt = format!(
            "SELECT json_object( \
               'current_bytes', length(CAST(json_extract(n.value,'$.document.blocks[0].text') AS BLOB)), \
               'current_prefix_hex', hex(substr(CAST(json_extract(n.value,'$.document.blocks[0].text') AS BLOB),1,16)), \
               'version_count', json_array_length(n.value,'$.versions'), \
               'versions', json((SELECT json_group_array(json_array( \
                 length(CAST(json_extract(v.value,'$.document.blocks[0].text') AS BLOB)), \
                 hex(substr(CAST(json_extract(v.value,'$.document.blocks[0].text') AS BLOB),1,16)))) \
                 FROM (SELECT value FROM json_each(n.value,'$.versions') LIMIT 4) v))) \
             FROM current_snapshot s, json_each(s.app_data_json,'$.notes') n \
             WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{TITLE}' LIMIT 2;"
        );
        let receipt = read_live_sqlite(&body_receipt).unwrap_or_else(|error| format!("read-only receipt failed: {error}"));
        let _ = fs::write(evidence.join("blank_body_sqlite_failure.txt"), receipt);
        return Err("Three blank authored lines did not survive version creation within budget".into());
    }
    capture(&evidence,"blank_body_committed");
    cmd(&["shell","am","force-stop",PACKAGE])?;
    if stopped_sqlite(&query)?.trim()!="1" { return Err("Blank-only body lost after force-stop".into()); }
    cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(7));
    sticky_home()?;
    if live_sqlite(&query)?.trim()!="1" { return Err("Blank-only body lost after restart".into()); }
    fs::write(evidence.join("result.txt"), "PASS: three Enter presses retained in both versions after force-stop and restart.\n").map_err(|e|e.to_string())?;
    Ok(())
}

// Scope the optional audit to this editor run on the signed emulator. A gate
// PASS with no matching callback is not proof that the ordering fix was hit.
fn focused_sticky_audit(log: &str, bookmark: &str, pid: &str) -> Option<(usize, String)> {
    if pid.is_empty() || !pid.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    let mut started = false;
    let mut merged = 0;
    let mut out = String::new();
    for line in log.lines() {
        let Some((tag, payload)) = line.split_once("): ") else { continue; };
        let Some(source) = tag.strip_prefix("I/NoteSaveLatency(") else { continue; };
        if payload == bookmark { started = true; continue; }
        if !started || source.trim() != pid { continue; }
        if !["phase=sticky_enter ", "phase=sticky_enter_applied ", "phase=sticky_enter_callback ",
            "phase=sticky_enter_layout "].iter().any(|prefix| payload.starts_with(prefix)) { continue; }
        merged += usize::from(payload.starts_with("phase=sticky_enter_callback ")
            && payload.split_ascii_whitespace().any(|segment| segment == "ordered_digit_enter=true"));
        out.push_str(payload);
        out.push('\n');
    }
    started.then_some((merged, out))
}

#[test]
fn sticky_audit_scopes_only_current_bookmark_and_process() {
    let trace = "I/NoteSaveLatency( 9): phase=sticky_enter_callback ordered_digit_enter=true\n\
        I/NoteSaveLatency( 1): bookmark-current\n\
        I/NoteSaveLatency(99): phase=sticky_enter_callback ordered_digit_enter=true\n\
        I/NoteSaveLatency( 9): phase=sticky_enter_applied ordered_digit_enter=true\n\
        I/NoteSaveLatency( 9): phase=sticky_enter_callback ordered_digit_enter=false\n\
        I/NoteSaveLatency( 9): phase=sticky_enter_callback ordered_digit_enter=true\n";
    let (merged, lines) = focused_sticky_audit(trace, "bookmark-current", "9").unwrap();
    assert_eq!((merged, lines.lines().count()), (1, 3));
    assert!(focused_sticky_audit(trace, "bookmark-missing", "9").is_none());
    assert!(focused_sticky_audit(trace, "bookmark-current", "9 99").is_none());
}

fn sticky_version_pressure(root: &Path, rounds: usize) -> Result<String, String> {
    let evidence = root.join("sticky_version_pressure");
    fs::create_dir_all(&evidence).map_err(|e|e.to_string())?;
    cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(7));
    sticky_home()?;
    if !tap_any(&["新建","New"])? { return Err("No sticky create action".into()); }
    let mut fields: Vec<Node> = elements(&dump()?).into_iter().filter(|n|
        n.class_name.ends_with("EditText") && n.bounds[2]>n.bounds[0] && n.bounds[3]>n.bounds[1]).collect();
    fields.sort_by_key(|n|n.bounds[1]);
    if fields.len()<2 { capture(&evidence,"missing_editor_fields"); return Err("Sticky editor did not expose title and body".into()); }
    tap(&fields[0])?;
    cmd(&["shell","input","text",STICKY_TITLE])?;
    let body = elements(&dump()?).into_iter().filter(|n|n.class_name.ends_with("EditText")
        && n.bounds[2]>n.bounds[0] && n.bounds[3]>n.bounds[1]).max_by_key(|n|n.bounds[1])
        .ok_or("Sticky body unavailable")?;
    let pid = cmd(&["shell", "pidof", PACKAGE]).unwrap_or_default();
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos()).unwrap_or_default();
    let bookmark = format!("tenrate_sticky_authored_{}_{stamp}", std::process::id());
    let bookmark_written = cmd(&["shell", "log", "-p", "i", "-t", "NoteSaveLatency", &bookmark]).is_ok();
    tap(&body)?;
    let mut expected = String::new();
    for (index, gap) in [1, 2, 3, 1, 1, 1].into_iter().enumerate() {
        let row = sticky_authored_row(index);
        type_sticky_row(&row)?;
        expected.push_str(&row);
        for _ in 0..gap {
            cmd(&["shell", "input", "keyevent", "KEYCODE_ENTER"])?;
            expected.push('\n');
        }
        verify_sticky_body_progress(&evidence, index, &expected)?;
        println!("Typed and verified sticky authored row {}", index + 1);
    }
    cmd(&["shell","input","keyevent","4"])?;
    sleep(Duration::from_millis(600));
    // Validate input separately from persistence. Preserve the same rapid
    // input sequence and fail rather than retrying or repairing lost digits.
    let authored = reveal_sticky_version_bar(1)?;
    let validation = verify_sticky_authored_input(&evidence, &authored);
    // Read once after the complete input and before timing any version action.
    let audit = if bookmark_written {
        android_board_adb::output_with_limits(
            "sticky input audit", &["logcat", "-d", "-v", "brief", "-s", "NoteSaveLatency:I"],
            Duration::from_secs(3), Duration::from_millis(200),
        ).ok().and_then(|output| String::from_utf8(output.stdout).ok())
            .and_then(|log| focused_sticky_audit(&log, &bookmark, pid.trim()))
    } else { None };
    let report = audit.map_or_else(|| "sticky_enter_audit=unavailable\n".to_owned(),
        |(merged, lines)| format!("sticky_enter_audit=available ordered_digit_enter_count={merged}\n{lines}"));
    println!("{}", report.lines().next().unwrap_or_default());
    let _ = fs::write(evidence.join("sticky_enter_audit.txt"), report);
    validation?;
    // The real version panel is the same control shown in the reported screenshot.
    let mut metrics = String::new();
    for round in 1..=rounds {
        if let Err(error) = reveal_sticky_version_bar(round) {
            capture(&evidence,"version_header_not_visible");
            return Err(error);
        }
        let action = find(&["下一个版本","Next version"])?.ok_or("Sticky version create action unavailable")?;
        let writer = if round%4==0 { Some(hold_sqlite_writer()?) } else { None };
        let started = std::time::Instant::now();
        send_tap(&action)?;
        let expected=round+1;
        let label=format!("版本 {expected} / {expected}");
        let mut confirmed=false;
        while started.elapsed().as_millis()<=STICKY_BUDGET_MS {
            let xml=dump()?;
            let durable = sticky_stack(expected)?;
            let visible = xml.contains(&label) && !xml.contains("正在创建新版本");
            println!("Sticky version {expected}: elapsed={}ms visible={visible} durable={durable}", started.elapsed().as_millis());
            if visible && durable {
                confirmed=true;
                break;
            }
            sleep(Duration::from_millis(150));
        }
        if let Some(writer)=writer { writer.join().map_err(|_|"Sticky writer thread panicked")??; }
        let elapsed=started.elapsed().as_millis();
        metrics.push_str(&format!("{round},{elapsed},{confirmed}\n"));
        fs::write(evidence.join("version_elapsed_ms.csv"), &metrics).map_err(|e|e.to_string())?;
        if !confirmed || elapsed>STICKY_BUDGET_MS {
            capture(&evidence,"version_failure");
            return Err(format!("Sticky version {expected} did not receive exact UI and SQLite receipt within {STICKY_BUDGET_MS} ms: {elapsed}ms"));
        }
    }
    capture(&evidence,"all_versions_committed");
    cmd(&["shell","am","force-stop",PACKAGE])?;
    if !sticky_stack(rounds+1)? { return Err("Sticky version stack lost or duplicated after force-stop".into()); }
    cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(7));
    sticky_home()?;
    if !tap_any(&[STICKY_TITLE])? { return Err("Persisted sticky note not visible after restart".into()); }
    let expected=rounds+1;
    let xml=reveal_sticky_version_bar(expected)?;
    if !xml.contains(&format!("版本 {expected} / {expected}")) || !sticky_stack(expected)? {
        capture(&evidence,"restart_failure");
        return Err("Sticky version stack did not reopen intact".into());
    }
    capture(&evidence,"reopened_versions");
    let share_report = sticky_export_newlines(&evidence)?;
    println!("{share_report}");
    Ok(format!("Sticky: {rounds} real UI version creates including {} competing SQLite writers, each <= {STICKY_BUDGET_MS}ms with unique durable IDs, exact latest pointer and retained marker in every version; force-stop and restart verified. {share_report}", rounds / 4))
}

// Exercise the real WebView commit bridge after TXT -> RTF conversion,
// rather than asserting only the Rust-generated HTML or the displayed label.
fn sticky_rich_roundtrip(root: &Path, prior_versions: usize) -> Result<String, String> {
    let evidence = root.join("sticky_rich_roundtrip");
    fs::create_dir_all(&evidence).map_err(|e|e.to_string())?;
    // Dismiss the real share sheet before killing its originating activity.
    let foreground = dump()?;
    if foreground.contains("package=\"com.android.intentresolver\"") {
        cmd(&["shell","input","keyevent","4"])?;
        sleep(Duration::from_millis(700));
    }
    cmd(&["shell","am","force-stop",PACKAGE])?;
    cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(7));
    sticky_home()?;
    if !tap_any(&[STICKY_TITLE])? { return Err("Sticky note missing before RTF roundtrip".into()); }
    if !tap_any(&["更多","More"])? || !tap_any(&["切到富文本"])? {
        capture(&evidence,"rich_mode_missing");
        return Err("Could not switch real sticky editor to RTF".into());
    }
    sleep(Duration::from_millis(900));
    let xml = dump()?;
    if !xml.contains("RTF") || !xml.contains("android.webkit.WebView") {
        capture(&evidence,"rich_editor_missing");
        return Err("RTF editor did not become active".into());
    }
    let expected = prior_versions + 1;
    let authored_hex = sticky_authored_body().as_bytes().iter()
        .map(|b|format!("{b:02X}")).collect::<String>();
    // The prior latest becomes RTF when the editor commits before creating the
    // next version. All earlier historical snapshots must retain exact text.
    let query = format!(
        "SELECT count(*) FROM current_snapshot s, json_each(s.app_data_json,'$.notes') n \
         WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{STICKY_TITLE}' \
         AND json_extract(n.value,'$.document.richTextEnabled')=1 \
         AND hex(json_extract(n.value,'$.document.richTextPlainText'))='{authored_hex}' \
         AND json_array_length(n.value,'$.versions')={expected} \
         AND (SELECT count(DISTINCT json_extract(v.value,'$.id')) FROM json_each(n.value,'$.versions') v)={expected} \
         AND (SELECT count(*) FROM json_each(n.value,'$.versions') v WHERE \
           hex(CASE WHEN json_extract(v.value,'$.document.richTextEnabled')=1 \
           THEN json_extract(v.value,'$.document.richTextPlainText') ELSE json_extract(v.value,'$.document.blocks[0].text') END)='{authored_hex}')={expected} \
         AND (SELECT count(*) FROM json_each(n.value,'$.versions') v WHERE json_extract(v.value,'$.isLatest')=1 \
           AND json_extract(v.value,'$.id')=json_extract(n.value,'$.latestVersionId') \
           AND json_extract(v.value,'$.document.richTextEnabled')=1)=1;"
    );
    reveal_sticky_version_bar(prior_versions)?;
    let action = find(&["下一个版本","Next version"])?.ok_or("RTF version create action missing")?;
    let started = std::time::Instant::now();
    send_tap(&action)?;
    let mut confirmed = false;
    while started.elapsed().as_millis() <= STICKY_BUDGET_MS {
        let ui = dump()?;
        let durable = live_sqlite(&query)?.trim()=="1";
        let visible = ui.contains(&format!("版本 {expected} / {expected}")) && !ui.contains("正在创建新版本");
        println!("RTF version {expected}: elapsed={}ms visible={visible} durable={durable}", started.elapsed().as_millis());
        if visible && durable {
            confirmed = true;
            break;
        }
        sleep(Duration::from_millis(150));
    }
    let elapsed = started.elapsed().as_millis();
    fs::write(evidence.join("version_elapsed_ms.txt"),format!("{elapsed}\n")).map_err(|e|e.to_string())?;
    if !confirmed || elapsed>STICKY_BUDGET_MS {
        capture(&evidence,"rtf_version_failure");
        return Err(format!("RTF version commit changed authored lines or exceeded budget: {elapsed}ms"));
    }
    capture(&evidence,"rich_committed");
    cmd(&["shell","am","force-stop",PACKAGE])?;
    if stopped_sqlite(&query)?.trim()!="1" { return Err("RTF body or historical versions changed after force-stop".into()); }
    cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(7));
    sticky_home()?;
    if !tap_any(&[STICKY_TITLE])? { return Err("RTF note missing after restart".into()); }
    let xml = reveal_sticky_version_bar(expected)?;
    if !xml.contains("RTF") || !xml.contains(&format!("版本 {expected} / {expected}"))
        || live_sqlite(&query)?.trim()!="1" {
        capture(&evidence,"rtf_restart_failure");
        return Err("RTF note did not reopen with exact original line boundaries".into());
    }
    capture(&evidence,"rich_reopened");
    let report = sticky_export_newlines(&evidence)?;
    Ok(format!("PASS: RTF WebView version creation and restart retained every authored line in {expected} versions, {elapsed}ms. {report}"))
}

fn stopped_history_readback() -> Result<String, String> {
    require_stopped_app()?;
    let readback = cmd(&["shell", "/data/local/tmp/tenrate_history_readback", "--verify-stopped",
        DATABASE, DEVICE_MANIFEST, &HISTORY_ROWS.to_string()])?;
    require_stopped_app()?;
    Ok(readback)
}

fn run(root: &Path) -> Result<String, String> {
    HISTORY_TRANSPORT.store(true, std::sync::atomic::Ordering::Relaxed);
    let trace = root.join("history_stages.log");
    fs::write(&trace, format!("profile={} history_rows={HISTORY_ROWS}\n", ACTIVE.name)).map_err(|e| e.to_string())?;
    stage(root, "startup.device", ORDINARY, || cmd(&["wait-for-device"]))?;
    let info = stage(root, "startup.package", ORDINARY, || cmd(&["shell", "dumpsys", "package", PACKAGE]))?;
    let version = installed_version(&info)?;
    stage(root, "startup.launch", ORDINARY, || cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY]))?;
    sleep(Duration::from_secs(7));
    stage(root, "startup.directory", MANIFEST, || directory(root))?;
    stage(root, "startup.seed_page", MANIFEST, || create_page(root, SEED, || Ok(())))?;
    stage(root, "startup.clear_logs", ORDINARY, || cmd(&["logcat", "-c"]))?;
    let startup = std::time::Instant::now();
    let manifest_sha = seed_history(root)?;
    let ready = timed_seed_recovery(root,
        || cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY]).map(|_| ()),
        || { sleep(Duration::from_secs(7)); directory(root) },
    );
    let elapsed = startup.elapsed().as_millis();
    println!("{HISTORY_ROWS} historical rows fixture preparation plus startup navigation: {elapsed} ms; ready={}", ready.is_ok());
    fs::write(root.join("history_startup_elapsed_ms.txt"), format!("{elapsed}\n"))
        .map_err(|e| e.to_string())?;
    let log = cmd(&["logcat", "-d", "-s", "StartupLatency:I", "GameTimerReminder:I", "SQLiteLog:W", "AndroidRuntime:E"])?;
    fs::write(root.join("history_startup_logcat.txt"), &log).map_err(|e| e.to_string())?;
    println!("{log}");
    let events = cmd(&["logcat", "-d", "-b", "events", "-s", "am_anr:I"])?;
    let anrs = app_anrs(&events);
    fs::write(root.join("history_startup_anr.txt"), anrs.join("\n")).map_err(|e| e.to_string())?;
    if let Some(reason) = anrs.first() {
        return Err(format!("Android reported an application ANR during history recovery: {reason}"));
    }
    ready?;
    cmd(&["logcat", "-c"])?;
    let mut unchecked_history = None;
    let saved_millis = create_node(root, CREATED, false, true, || {
        // Add after startup so the local write itself encounters the old full-scan trigger.
        unchecked_history = Some(insert_history_without_digest()?);
        cmd(&["shell", "touch", "-m", "-t", "200001010000.00", PRIMARY_MIRROR])?;
        cmd(&["shell", &format!(": > {DIAGNOSTIC_LOG}")])?;
        Ok(())
    })?;
    fs::write(root.join("save_elapsed_ms.txt"), format!("{saved_millis}\n"))
        .map_err(|e| e.to_string())?;
    let scope = inspect_preflight_logs(root)?;
    let unchecked_history = unchecked_history.ok_or("Missing live history fixture")?;
    let still_retained = live_sqlite(&format!(
        "SELECT COUNT(*) FROM snapshot_history WHERE id = {unchecked_history} AND sha256 = '';"
    ))?;
    if still_retained.trim() != "1" {
        return Err("Foreground save consumed the unchecked history row instead of preserving it for recovery".into());
    }
    let original_unchecked = live_sqlite(&format!(
        "SELECT schema_version, revision, item_count, created_at_epoch_millis, hex(CAST(app_data_json AS BLOB)) \
         FROM snapshot_history WHERE id={unchecked_history} AND workspace_key='guest' AND sha256='';"
    ))?;
    if original_unchecked.trim().is_empty() {
        return Err("Cannot read the original unchecked history bytes".into());
    }
    // Follow a page commit with root and nested folders under the same history load.
    directory(root)?;
    let folder_evidence = root.join("folder_creation");
    fs::create_dir_all(&folder_evidence).map_err(|e| e.to_string())?;
    let root_folder_ms = create_node(&folder_evidence, ROOT_FOLDER, true, true, || Ok(()))?;
    capture(&folder_evidence, "root_folder_committed");
    let nested_folder_ms = create_node(&folder_evidence, NESTED_FOLDER, true, true, || Ok(()))?;
    capture(&folder_evidence, "nested_folder_committed");
    // Reproduce the reported folder -> new child page sequence under real
    // historical load. A timeout that merely unlocks the dialog is not success.
    let nested_page_ms = create_node(&folder_evidence, NESTED_PAGE, false, true, || Ok(()))?;
    capture(&folder_evidence, "nested_page_committed");
    fs::write(folder_evidence.join("creation_elapsed_ms.txt"),
        format!("root_folder={root_folder_ms}\nnested_folder={nested_folder_ms}\nnested_page={nested_page_ms}\n"))
        .map_err(|e| e.to_string())?;
    edit_nested_page(&folder_evidence)?;
    let mut returned_to_folder = false;
    for _ in 0..12 {
        let current = dump()?;
        if prove_directory(&current, Some(NESTED_FOLDER)) {
            returned_to_folder = true;
            break;
        }
        sleep(Duration::from_millis(300));
    }
    if !returned_to_folder {
        capture(&folder_evidence, "child_page_return_failed");
        return Err("New child page did not return to its parent directory".into());
    }
    for parent in [Some(ROOT_FOLDER), None] {
        if !tap_any(&["返回", "Back"])? {
            return Err("Could not navigate from created folder to its parent".into());
        }
        let view = dump()?;
        let current = visible_app_nodes(&view);
        if !prove_directory(&view, parent) || (parent.is_none()
            && unique_label(&current, &["知识设置", "Knowledge settings"]).is_none()) {
            capture(&folder_evidence, "wrong_parent_after_back");
            return Err("Back did not reach the expected parent before the contended save".into());
        }
    }
    directory(root)?;
    let mirror_dir = PRIMARY_MIRROR.rsplit_once('/').unwrap().0;
    let original_mode = cmd(&["shell", "stat", "-c", "%a", mirror_dir])?;
    cmd(&["shell", "chmod", "0555", mirror_dir])?;
    let mut writer = None;
    let contended_save = create_node(root, CONTENDED, false, true, || {
        cmd(&["shell", &format!(": > {DIAGNOSTIC_LOG}")])?;
        cmd(&["logcat", "-c"])?;
        writer = Some(hold_sqlite_writer()?);
        Ok(())
    });
    if let Some(writer) = writer {
        writer.join().map_err(|_| "SQLite writer thread panicked")??;
    }
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    cmd(&["shell", "chmod", original_mode.trim(), mirror_dir])?;
    let contended_millis = contended_save?;
    if cmd(&["exec-out", "cat", PRIMARY_MIRROR])?.contains(CONTENDED) {
        return Err("Expected the blocked recovery copy to lag behind the visible save".into());
    }
    let trace = cmd(&["logcat", "-d", "-s", "NoteSaveLatency:I"])?;
    fs::write(root.join("contended_receipt_trace.txt"), &trace).map_err(|e| e.to_string())?;
    if !trace.contains("phase=sqlite_receipt mirrors=queued") {
        return Err("The confirmed save did not exercise deferred recovery mirrors".into());
    }
    let diagnostics = cmd(&["exec-out", "cat", DIAGNOSTIC_LOG])?;
    fs::write(root.join("contended_save_diagnostics.txt"), &diagnostics)
        .map_err(|error| error.to_string())?;
    if !diagnostics.contains("phase=outer_sqlite_begin_wait")
        && !diagnostics.contains("phase=hierarchy_write_lock")
    {
        return Err("The competing SQLite writer did not exercise a recorded save wait".into());
    }
    let (durable_history, packed_before) = persisted_after_restart(root, CREATED)?;
    let mut repaired = false;
    for _ in 0..25 {
        if cmd(&["exec-out", "cat", PRIMARY_MIRROR])?.contains(CONTENDED) {
            repaired = true;
            break;
        }
        sleep(Duration::from_millis(400));
    }
    if !repaired { return Err("Verified startup did not repair the stale recovery copy".into()); }
    sleep(Duration::from_secs(4));
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    require_stopped_app()?;
    let quarantined_history = stopped_sqlite(&format!(
        "SELECT COUNT(*) FROM snapshot_quarantine WHERE workspace_key='guest' \
         AND source_table='snapshot_history' AND source_row_id='{unchecked_history}' \
         AND stored_sha256='' AND reason='sha256_mismatch' AND length(app_data_json)>0;"
    ))?;
    if quarantined_history != "1" {
        return Err("Startup recovery did not preserve the unchecked history row in quarantine".into());
    }
    let preserved_unchecked = stopped_sqlite(&format!(
        "SELECT schema_version, revision, item_count, source_timestamp_epoch_millis, hex(CAST(app_data_json AS BLOB)) \
         FROM snapshot_quarantine WHERE workspace_key='guest' AND source_table='snapshot_history' \
         AND source_row_id='{unchecked_history}' AND reason='sha256_mismatch' AND stored_sha256='' AND stored_envelope_sha256='';"
    ))?;
    if original_unchecked.trim() != preserved_unchecked {
        return Err("Quarantined history bytes or metadata changed during restart".into());
    }
    let packed_after = packed_legacy_rows()?;
    if packed_after <= packed_before {
        return Err(format!("Legacy authentication did not resume after restart: {packed_before} to {packed_after} packed rows"));
    }
    // The app has reopened its real legacy store, quarantined the fault and
    // resumed packing. Inspect the same live database after process death.
    if device_manifest_sha256()? != manifest_sha {
        return Err("Original history reference changed between seeding and process death".into());
    }
    let readback = stage(root, "stopped.verify_bytes", FULL_SCAN, stopped_history_readback)?;
    let per_row: u64 = fs::read_to_string(root.join("history_payload_bytes.txt"))
        .map_err(|e| e.to_string())?.trim().parse().map_err(|_| "Invalid seeded payload length")?;
    let wanted = format!("verified_rows={HISTORY_ROWS} plain={} packed={packed_after} payload_bytes={} quick_check=ok",
        HISTORY_ROWS - packed_after, per_row * HISTORY_ROWS as u64);
    if readback.trim() != wanted {
        return Err(format!("Unexpected on-device history readback receipt: {}", readback.trim()));
    }
    fs::write(root.join("stopped_history_readback.txt"), &readback).map_err(|e| e.to_string())?;
    cmd(&["shell", "rm", DEVICE_MANIFEST])?;
    println!("{wanted}");
    let sticky_report = sticky_version_pressure(root, STICKY_ROUNDS)?;
    println!("{sticky_report}");
    Ok(format!(
        "PASS: Android {version} upgraded a v5 database with {durable_history} retained SQLite snapshots. With an unchecked historical row inserted after startup, click-to-visible save took {saved_millis} ms with {scope}, and the row remained in history until startup recovery moved it to quarantine. With a competing SQLite writer and a read-only mirror directory, save took {contended_millis} ms. Both pages were durable after force-stop while the JSON mirror was still stale. Root folder, nested folder and nested page took {root_folder_ms}/{nested_folder_ms}/{nested_page_ms} ms and survived with exactly one node each and the correct parent IDs. Nested page passed {EDIT_ROUNDS} real body edits (including independent writer contention and actual background/resume), each with UI and SQLite receipt within {EDIT_BUDGET_MS} ms; {BURST_ROUNDS} additional rapid input events followed by immediate final edit/Back and all body markers survived process death. Restart repaired the mirror and reopened the first page. Background authentication resumed from {packed_before} to {packed_after} packed legacy rows, preserving all {HISTORY_ROWS} original unsealed histories. {sticky_report}"
    ))
}

const STORAGE_CHECKPOINTS: [usize; 5] = [100, 500, 1000, 2500, 3000];
const STORAGE_ROUNDS: usize = STORAGE_CHECKPOINTS[STORAGE_CHECKPOINTS.len() - 1];

fn storage_receipt(expected: &str) -> Result<Option<String>, String> {
    // Pin the latest history identity and exact current bytes in the same
    // read transaction as the single-text-block receipt, without a writer.
    let result = read_live_sqlite(&format!(
        "SELECT h.id,h.sha256,h.envelope_sha256,hex(s.app_data_json) \
         FROM current_snapshot s, json_each(s.app_data_json,'$.notes') n, snapshot_history h \
         WHERE h.id=(SELECT max(id) FROM snapshot_history) AND h.workspace_key='guest' \
         AND s.workspace_key='guest' AND json_extract(n.value,'$.title')='{NESTED_PAGE}' \
         AND json_array_length(n.value,'$.document.blocks')=1 \
         AND json_extract(n.value,'$.document.blocks[0].text')='{expected}';"
    ))?;
    Ok((result.lines().count() == 1).then(|| result.trim().to_owned()))
}

fn storage_sample(root: &Path, stage: &str) -> Result<(), String> {
    android_storage_growth_evidence::capture(root, stage, DATABASE, NESTED_PAGE,
        |script| cmd(&["shell", script]))
}

fn wait_storage_body(root: &Path, round: usize, expected: &str, started: std::time::Instant,
                     csv: &mut fs::File, input: Result<String, String>) -> Result<String, String> {
    let mut trace = android_storage_edit_receipts::Round::default();
    let result = input.and_then(|_| trace.wait(expected, Duration::from_millis(EDIT_BUDGET_MS as u64),
        || started.elapsed(), sleep, dump, || storage_receipt(expected)));
    match result {
        Ok((elapsed, receipt)) => {
            trace.record(csv, round, elapsed, expected.len(), "exact_ui_and_sqlite")?;
            Ok(receipt)
        }
        Err(error) => {
            // Record the failed round immediately, before extra diagnostic reads.
            trace.record(csv, round, started.elapsed(), expected.len(), "failed")?;
            if let Err(e) = trace.failure(root, round, expected, &error) {
                eprintln!("Storage failed-round diagnostic unavailable: {e}");
            }
            Err(format!("Storage edit round {round}: {error}"))
        }
    }
}

fn application_events<'a>(events: &'a str, tag: &str) -> Vec<&'a str> {
    events.lines().filter(|line| {
        line.split_once(tag).and_then(|(_, entry)| entry.split_once('['))
            .and_then(|(_, fields)| fields.split(',').nth(2))
            .is_some_and(|process| process.trim().split(':').next() == Some(PACKAGE))
    }).collect()
}

fn app_anrs(events: &str) -> Vec<&str> {
    application_events(events, "am_anr")
}

// Do not clear a fixture until a live emulator shell has answered and the
// app's event buffer has been checked. No operation on application data here.
fn check_fixture_events(root: &Path) -> Result<(), String> {
    let events = cmd(&["-e", "logcat", "-d", "-b", "events", "-s", "am_anr:I", "am_crash:I"])?;
    let summary = FixtureEvents::read(&events);
    let counts = format!(
        "app_anr={} app_crash={} pixel_launcher_anr={}",
        summary.hangs, summary.crashes, summary.launcher_hangs
    );
    fs::write(root.join("before_reset.txt"), &counts).map_err(|e| e.to_string())?;
    println!("{counts}");
    if !summary.allows_reset() {
        return Err("Application crash or ANR before scenario reset".into());
    }
    Ok(())
}

struct FixtureEvents {
    hangs: usize,
    crashes: usize,
    launcher_hangs: usize,
}

impl FixtureEvents {
    fn read(events: &str) -> Self {
        Self {
            hangs: app_anrs(events).len(),
            crashes: application_events(events, "am_crash").len(),
            launcher_hangs: events.lines().filter(|line| {
                line.contains("am_anr") && line.contains(",com.google.android.apps.nexuslauncher,")
            }).count(),
        }
    }

    fn allows_reset(&self) -> bool {
        self.hangs == 0 && self.crashes == 0
    }
}

#[cfg(test)]
#[test]
fn create_controls_and_title_fields_are_not_interchangeable() {
    let node = |text: &str, class: &str| format!(
        r#"<node package="{PACKAGE}" class="{class}" enabled="true" text="{text}" bounds="[209,543][395,595]" />"#);
    let label = |text| node(text, "android.widget.TextView");
    let button = r#"<node package="com.ofairyo.gridtimer" enabled="true" clickable="true" bounds="[74,506][529,632]">"#;
    let directory = format!("{button}{}</node>{}{}{}", label("新建子页面"), label("新建子文件夹"),
        label("读取排序"), label("知识设置"));
    assert!(create_entry(&directory, false).is_some());
    assert!(create_entry(&directory.replacen("enabled=\"true\"", "enabled=\"false\"", 1), false).is_none());
    assert!(create_entry(&(directory.clone() + &label("新建子页面")), false).is_none());
    assert!(title_field(&visible_app_nodes(&directory), false).is_none());
    let field = node("", "android.widget.EditText");
    let dialog = format!("{}{field}{}{}", label("新建页面"), label("取消"), label("确定"));
    assert!(title_field(&visible_app_nodes(&dialog), false).is_some());
    assert!(title_field(&visible_app_nodes(&dialog), true).is_none());
    assert!(title_field(&visible_app_nodes(&(dialog.clone() + &field)), false).is_none());
    assert!(title_field(&visible_app_nodes(&dialog.replace(PACKAGE, "unrelated")), false).is_none());
}

#[cfg(test)]
mod startup_events {
    #[test]
    fn launcher_hangs_cannot_hide_an_application_broadcast_timeout() {
        let launcher = "I am_anr  : [0,83,com.google.android.apps.nexuslauncher,1,other]";
        let timer = "I am_anr  : [0,47,com.ofairyo.gridtimer,1,Broadcast of Intent { act=android.intent.action.BOOT_COMPLETED }]";
        let events = format!("{launcher}\n{timer}");
        assert_eq!(super::app_anrs(&events), vec![timer]);
        assert!(super::FixtureEvents::read(launcher).allows_reset());
        assert!(!super::FixtureEvents::read(&events).allows_reset());
        let crash = "I am_crash : [0,47,com.ofairyo.gridtimer:worker,1,java.lang.Error]";
        assert!(!super::FixtureEvents::read(crash).allows_reset());
    }
}

fn storage_growth(root: &Path) -> Result<String, String> {
    ensure_emulator_root()?;
    android_storage_launcher_diagnostic::await_home(root)?;
    let version = installed_version(&cmd(&["shell", "dumpsys", "package", PACKAGE])?)?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(7));
    directory(root)?;
    create_folder(root, NESTED_FOLDER)?;
    create_page(root, NESTED_PAGE, || Ok(()))?;
    ensure_append_caret(root, "", "storage_initial")?;
    let mut body = String::from("7391804025006010");
    use std::io::Write;
    let mut csv = fs::File::create(root.join("storage_edit_receipts.csv")).map_err(|e| e.to_string())?;
    writeln!(csv, "{}", android_storage_edit_receipts::HEADER).map_err(|e| e.to_string())?;
    let started = std::time::Instant::now();
    let input = cmd(&["shell", "input", "text", &body]);
    let initial = wait_storage_body(root, 0, &body, started, &mut csv, input)?;
    storage_sample(root, "0000")?;
    let mut original = android_storage_growth_gate::Original::capture(&initial)?;
    for round in 1..=STORAGE_ROUNDS {
        // Only the final digit changes; actual user content does not grow.
        // The cursor was independently confirmed by the previous receipt.
        let digit = if round % 2 == 1 { '1' } else { '0' };
        let started = std::time::Instant::now();
        let input = cmd(&["shell", &format!("input keyevent KEYCODE_DEL && input text {digit}")]);
        body.pop();
        body.push(digit);
        let receipt = wait_storage_body(root, round, &body, started, &mut csv, input)?;
        original.rotate(&receipt).map_err(|error| format!("Storage history round {round}: {error}"))?;
        if STORAGE_CHECKPOINTS.contains(&round) {
            storage_sample(root, &format!("{round:04}"))?;
        }
    }
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    require_stopped_app()?;
    if storage_receipt(&body)?.is_none() { return Err("Fixed-length authored body lost after process death".into()); }
    storage_sample(root, "stopped")?;
    original.verify(root, "stopped")?;
    android_storage_page_report::verified_pages(root, "stopped", DATABASE);
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(7));
    directory(root)?;
    if storage_receipt(&body)?.is_none() { return Err("Fixed-length authored body lost after restart".into()); }
    storage_sample(root, "restarted")?;
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    original.verify(root, "restarted")?;
    android_storage_page_report::verified_pages(root, "restarted", DATABASE);
    let size = android_storage_growth_gate::finish(root)?;
    Ok(format!("Android {version}: {STORAGE_ROUNDS} fixed-length edits with exact SQLite and UI receipts. Durability PASS: 3003 exact history rows and current bytes verified before and after restart. {size}"))
}

#[cfg(test)]
mod history_deadline_tests {
    use super::*;

    #[test]
    fn seeded_recovery_clock_includes_launch_and_directory_proof() {
        let dir = env::temp_dir().join(format!("tenrate-recovery-clock-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("history_stages.log");
        fs::write(&path, "").unwrap();
        let log = || fs::read_to_string(&path).unwrap();
        timed_seed_recovery(&dir, || {
            let lines = log();
            assert_eq!(lines.lines().next(), Some("BEGIN seed.recovered_directory limit_ms=600000"));
            assert!(lines.contains("BEGIN seed.relaunch"));
            Ok(())
        }, || {
            assert!(log().contains("END seed.relaunch status=ok"));
            assert!(!log().contains("END seed.recovered_directory"));
            Ok(())
        }).unwrap();
        assert!(log().contains("END seed.recovered_directory status=ok"));
        fs::write(&path, "").unwrap();
        let result = timed_seed_recovery(&dir, || Err("launch failed".into()),
            || panic!("a failed launch must never reach directory proof"));
        assert!(result.is_err());
        assert!(!log().contains("END seed.recovered_directory status=ok"));
        fs::write(&path, "").unwrap();
        let result = stage(&dir, "short_test_clock", Duration::from_millis(120), || {
            timed_seed_recovery(&dir, || Ok(()), || { sleep(Duration::from_millis(180)); Ok(()) })
        });
        assert!(result.is_err());
        assert!(log().contains("END seed.recovered_directory status=error"));
        assert!(!log().contains("END seed.recovered_directory status=ok"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn receipt_is_visible_before_work_and_nested_failure_is_preserved() {
        let dir = env::temp_dir().join(format!("tenrate-history-receipt-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("history_stages.log");
        fs::write(&path, "").unwrap();
        let result: Result<(), String> = stage(&dir, "outer", Duration::from_secs(2), || {
            assert!(fs::read_to_string(&path).unwrap().contains("BEGIN outer"));
            stage(&dir, "inner", FULL_SCAN, || {
                assert!(host_budget(FULL_SCAN)? <= Duration::from_secs(2));
                Err("no exact receipt".to_owned())
            })
        });
        assert_eq!(result.unwrap_err(), "history stage outer: history stage inner: no exact receipt");
        assert_eq!(host_budget(FULL_SCAN).unwrap(), FULL_SCAN);
        let log = fs::read_to_string(path).unwrap();
        assert_eq!(log.lines().map(|l| l.split_whitespace().take(2).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>(),
                   ["BEGIN outer", "BEGIN inner", "END inner", "END outer"]);
        assert_eq!(log.matches("status=error").count(), 2);
        fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn raw_process_capture_preserves_legitimate_nonzero_status_and_both_streams() {
        let output = android_board_adb::platform_output("pidof fixture", "/bin/sh",
            &["-c", "head -c 524288 /dev/zero & head -c 524288 /dev/zero >&2; wait; exit 1"],
            Duration::from_secs(5), Duration::from_millis(25)).unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(output.stdout, vec![0; 524288]);
        assert_eq!(output.stderr, vec![0; 524288]);
    }
}

fn main() {
    let path = env::args_os().nth(1).map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("knowledge_save_evidence"));
    fs::create_dir_all(&path).expect("evidence directory");
    let mode = env::args().nth(2);
    if mode.as_deref() == Some("--knowledge-move") {
        if let Err(error) = android_knowledge_move_acceptance::require_hosted_fixture() {
            eprintln!("Knowledge move fixture preflight failed: {error}");
            std::process::exit(1);
        }
    }
    if mode.as_deref() == Some("--before-reset") {
        if let Err(error) = check_fixture_events(&path) {
            eprintln!("Cannot verify emulator before reset: {error}");
            std::process::exit(1);
        }
        return;
    }
    let workload = format!("profile={}\nhistory_rows={HISTORY_ROWS}\nhistory_padding_bytes={HISTORY_PADDING_BYTES}\nedit_rounds={EDIT_ROUNDS}\nburst_rounds={BURST_ROUNDS}\nsticky_rounds={STICKY_ROUNDS}\nsave_budget_ms={SAVE_BUDGET_MS}\nrecovery_budget_seconds={RECOVERY_BUDGET_SECONDS}\n", ACTIVE.name);
    fs::write(path.join("stress_profile.txt"), &workload).expect("workload evidence");
    println!("{workload}");
    let result = if mode.as_deref() == Some("--storage-growth") {
        storage_growth(&path)
    } else if mode.as_deref() == Some("--knowledge-move") {
        android_knowledge_move_acceptance::run(&path)
    } else if mode.as_deref() == Some("--storage-migration") {
        android_storage_migration_probe::run(&path)
    } else if mode.as_deref() == Some("--pdf-attachment") {
        android_functional_foreground::await_home(&path)
            .and_then(|_| android_word_acceptance::run_pdf_attachment(&path))
    } else if mode.as_deref()==Some("--legacy-resume") {
        #[cfg(verify_legacy_cursor)]
        { android_legacy_resume::run(&path) }
        #[cfg(not(verify_legacy_cursor))]
        { Err("Legacy cursor scenario requires its own isolated build".into()) }
    } else if mode.as_deref()==Some("--rewrite-race") {
        android_sticky_integrity::rewrite(&path)
    } else if mode.as_deref()==Some("--sticky-lines") {
        android_sticky_integrity::line_movement(&path)
    } else if matches!(mode.as_deref(), Some("--income" | "--income-limit")) {
        android_sticky_integrity::ledger(&path,mode.as_deref()==Some("--income-limit"))
    } else if matches!(mode.as_deref(), Some("--folder-title" | "--sticky-title")) {
        android_sticky_integrity::header(&path,mode.as_deref()==Some("--folder-title"))
    } else if mode.as_deref() == Some("--word") {
        android_functional_foreground::await_home(&path)
            .and_then(|_| android_word_acceptance::run(&path))
    } else if matches!(mode.as_deref(), Some("--sticky-spaces" | "--sticky-untitled" | "--sticky-upgrade")) {
        android_sticky_integrity::run(&path, mode.as_deref() == Some("--sticky-spaces"),
            mode.as_deref() == Some("--sticky-upgrade"))
    } else if mode.as_deref() == Some("--sticky-newlines") {
        // Standalone signed APK regression on clean state, before heavy load.
        // Still exercises real editing, four version commits (one competing
        // writer), exact SQLite bytes after process death and exported pixels.
        cmd(&["wait-for-device"])
            .and_then(|_| cmd(&["shell", "dumpsys", "package", PACKAGE]))
            .and_then(|info| installed_version(&info).map(|_| ()))
            .and_then(|_| ensure_emulator_root())
            .and_then(|_| sticky_blank_body(&path))
            .and_then(|_| sticky_version_pressure(&path, 4))
            .and_then(|plain| sticky_rich_roundtrip(&path, 5).map(|rich| format!("{plain}\n{rich}")))
    } else {
        run(&path)
    };
    capture(&path, "08_final");
    if result.is_err() {
        if mode.as_deref() == Some("--storage-growth") {
            if let Err(error) = storage_sample(&path, "failure") {
                eprintln!("Storage failure sample unavailable: {error}");
            }
        }
        if let Ok(trace) = cmd(&["logcat", "-d", "-s", "StartupLatency:I", "SQLiteLog:W", "AndroidRuntime:E", "NoteSaveLatency:I"]) {
            let _ = fs::write(path.join("failure_logcat.txt"), &trace);
            println!("{trace}");
        }
        if let Ok(trace) = cmd(&["exec-out", "cat", DIAGNOSTIC_LOG]) {
            let _ = fs::write(path.join("failure_diagnostics.txt"), trace);
        }
    }
    let report = match &result {
        Ok(message) => format!("# Android knowledge save emulator acceptance\n\n{message}\n\nOverall: PASS\n"),
        Err(error) => format!("# Android knowledge save emulator acceptance\n\nFailure: {error}\n\nOverall: FAILED / NOT VERIFIED\n"),
    };
    fs::write(path.join("report.md"), &report).expect("report");
    println!("{report}");
    if result.is_err() { std::process::exit(1); }
}
