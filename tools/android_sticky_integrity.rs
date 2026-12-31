//! 3.0.3.149 - Exact source text across editing, local commit and relaunch.
//! Only the hosted, disposable guest fixture is eligible. Never replay input.
use super::{
    android_functional_foreground, android_knowledge_move_acceptance, capture, cmd, dump,
    ensure_emulator_root, find, fs, installed_version, read_live_sqlite, sleep, sticky_home,
    stopped_sqlite, tap, tap_any, visible_app_nodes, Duration, Node, Path, ACTIVITY, PACKAGE,
};
use std::time::Instant;

const FIRST: &str = "7362918504";
const SECOND: &str = "8120374956";

fn fields() -> Result<Vec<Node>, String> {
    let start = Instant::now();
    loop {
        let mut edit: Vec<_> = visible_app_nodes(&dump()?)
            .into_iter()
            .filter(|n| n.enabled && n.class_name.ends_with("EditText"))
            .collect();
        edit.sort_by_key(|n| n.bounds[1]);
        if edit.len() == 2 {
            return Ok(edit);
        }
        if start.elapsed() > Duration::from_secs(18) {
            return Err(format!("Expected title and body, found {} fields", edit.len()));
        }
        sleep(Duration::from_millis(250));
    }
}

fn read_fields(dir: &Path, stage: &str) -> Result<(String, String), String> {
    let edit = fields()?;
    let decode = |n: &Node| {
        n.label.replace("&#10;", "\n").replace("&#xA;", "\n").replace("&#xa;", "\n")
    };
    let pair = (decode(&edit[0]), decode(&edit[1]));
    let detail = format!("{stage}: title={:?} body={:?}", pair.0, pair.1);
    println!("{detail}");
    fs::write(dir.join(format!("{stage}.txt")), detail).map_err(|e| e.to_string())?;
    capture(dir, stage);
    Ok(pair)
}

fn start_session() -> Result<(), String> {
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(6));
    sticky_home()
}

fn key(code: &str) -> Result<(), String> {
    cmd(&["shell", "input", "keyevent", code])?;
    sleep(Duration::from_millis(350));
    Ok(())
}

fn exact_hex(input: &str) -> String {
    input.as_bytes().iter().map(|b| format!("{b:02X}")).collect()
}

fn installed_digest(expected: &str) -> Result<(), String> {
    let paths = cmd(&["shell", "pm", "path", PACKAGE])?;
    let base = paths.trim().strip_prefix("package:").ok_or("No APK for probe")?;
    if paths.lines().count() != 1 || !base.starts_with("/data/app/") || !base.ends_with("/base.apk") ||
        !base.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-_.=~+".contains(&b)) {
        return Err("Unexpected installed APK path".into());
    }
    let digest = cmd(&["shell", "sha256sum", base])?;
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit())
        || digest.split_whitespace().next() != Some(expected) {
        return Err("Installed APK hash differs from the signed file".into());
    }
    println!("Verified installed APK SHA256={expected}");
    Ok(())
}

pub(super) fn run(root: &Path, spaces: bool, upgrade: bool) -> Result<String, String> {
    android_knowledge_move_acceptance::require_hosted_fixture()?;
    let expected_digest = std::env::var("APK_SHA256").map_err(|e| e.to_string())?;
    let before = cmd(&["shell", "dumpsys", "package", PACKAGE])?;
    ensure_emulator_root()?;
    if upgrade {
        if !before.lines().any(|l| l.trim() == "versionName=3.0.3.148") ||
            !before.lines().any(|l| l.trim().starts_with("versionCode=30281 ")) {
            return Err("Upgrade fixture must start with the previous signed package".into());
        }
        installed_digest(&std::env::var("PRIOR_SHA256").map_err(|e| e.to_string())?)?;
    } else {
        installed_version(&before)?;
        installed_digest(&expected_digest)?;
    }
    android_functional_foreground::await_home(root)?;
    cmd(&["shell", "pm", "grant", PACKAGE, "android.permission.POST_NOTIFICATIONS"])?;
    start_session()?;
    if !tap_any(&["新建", "New"])? {
        return Err("Sticky create action missing".into());
    }
    let title = if spaces { "7235001415" } else { "" };
    if spaces {
        tap(&fields()?[0])?;
        cmd(&["shell", "input", "text", title])?;
    }
    tap(&fields()?[1])?;
    if !spaces {
        key("KEYCODE_ENTER")?;
    }
    cmd(&["shell", "input", "text", FIRST])?;
    sleep(Duration::from_millis(500));
    if spaces {
        key("KEYCODE_SPACE")?;
        // Beyond the keyboard's rapid double-space punctuation interval.
        sleep(Duration::from_secs(2));
        key("KEYCODE_SPACE")?;
    } else {
        key("KEYCODE_ENTER")?;
        key("KEYCODE_ENTER")?;
    }
    cmd(&["shell", "input", "text", SECOND])?;
    if !spaces {
        key("KEYCODE_ENTER")?;
    }
    let body = if spaces {
        format!("{FIRST}  {SECOND}")
    } else {
        format!("\n{FIRST}\n\n{SECOND}\n")
    };
    let expected = (title.to_owned(), body.clone());
    let typed = read_fields(root, "01_entered")?;
    if !tap_any(&["完成", "Done"])? {
        return Err("Done control missing".into());
    }
    let started = Instant::now();
    loop {
        let view = dump()?;
        if view.contains("最近便签") && view.contains("回收站") {
            break;
        }
        if started.elapsed() > Duration::from_secs(12) {
            return Err("Editor did not return to collection".into());
        }
    }
    capture(root, "02_collection");
    let query = format!(
        "SELECT hex(coalesce(json_extract(n.value,'$.title'),''))||':'||\
         hex(json_extract(n.value,'$.document.blocks[0].text')) \
         FROM current_snapshot s,json_each(s.app_data_json,'$.notes') n \
         WHERE s.workspace_key='guest' AND instr(n.value,'{SECOND}')>0;"
    );
    let stored = format!("{}:{}", exact_hex(title), exact_hex(&body));
    let live = read_live_sqlite(&query)?.trim().to_owned();
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    let durable = stopped_sqlite(&query)?;
    let receipt = format!("expected={stored}\nlive={live}\nstopped={durable}\n");
    println!("{receipt}");
    fs::write(root.join("source_receipt.txt"), receipt).map_err(|e| e.to_string())?;
    if upgrade {
        if typed != expected || live != stored || durable != stored {
            return Err("Upgrade did not start with an exact previous document".into());
        }
        let path = std::env::var("TARGET_APK").map_err(|e| e.to_string())?;
        let install = super::cmd_for(&["install", "-r", &path], Duration::from_secs(150))?;
        if !install.lines().any(|l| l.trim() == "Success") {
            return Err(format!("Overlay upgrade failed: {install}"));
        }
        installed_digest(&expected_digest)?;
        if stopped_sqlite(&query)? != stored {
            return Err("Overlay changed the old row before the first cold open".into());
        }
        println!("Previous package upgraded without clearing data. Exact stored note before launch.");
    }
    let version = installed_version(&cmd(&["shell", "dumpsys", "package", PACKAGE])?)?;
    start_session()?;
    let summary = find(&["最近便签"])?.ok_or("Missing recent summary")?;
    tap(&summary)?;
    let reopened = read_fields(root, "03_reopened")?;
    if typed != expected || live != stored || durable != stored || reopened != expected {
        return Err(format!(
            "Sticky round trip: expected={expected:?} typed={typed:?} live_exact={} stopped_exact={} reopened={reopened:?}",
            live == stored, durable == stored
        ));
    }
    if !spaces {
        let new_title = "7285130649";
        tap(&fields()?[0])?;
        cmd(&["shell", "input", "text", new_title])?;
        let updated = (new_title.to_string(), body.clone());
        if read_fields(root, "04_edited_title")? != updated || !tap_any(&["完成", "Done"])? {
            return Err("Title-only edit lost body or could not be saved".into());
        }
        let deadline = Instant::now() + Duration::from_secs(24);
        let exact = format!("{}:{}", exact_hex(new_title), exact_hex(&body));
        loop {
            let scene = dump()?;
            if scene.contains("最近便签") && scene.contains("回收站") && read_live_sqlite(&query)?.trim() == exact {
                break;
            }
            if Instant::now() > deadline {
                return Err("Title edit and unmodified body did not commit to the same row".into());
            }
        }
        cmd(&["shell", "am", "force-stop", PACKAGE])?;
        let persisted = stopped_sqlite(&query)?;
        fs::write(root.join("updated_receipt.txt"), format!("expected={exact}\nstopped={persisted}\n"))
            .map_err(|e| e.to_string())?;
        if persisted != exact { return Err("Stopped SQLite body differs after retitling".into()); }
        start_session()?;
        tap(&find(&["最近便签"])?.ok_or("Missing updated recent summary")?)?;
        if read_fields(root, "05_edited_cold_open")? != updated {
            return Err("Second cold launch differs after editing only the title".into());
        }
    }
    Ok(format!(
        "PASS: Android {version} preserved {} in both fields, SQLite before and after process death, and the reopened recent note. Previous signed installation upgraded={upgrade}.",
        if spaces { "two deliberate spaces" } else { "an empty title and all leading, internal and trailing lines" }
    ))
}
