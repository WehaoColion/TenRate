//! Supplemental signed-device probe for a legal move into a sibling knowledge page.
//! It creates one synthetic fixture through the app and never retries a write.
use super::{
    android_launcher_ready, capture, cmd, create_node, directory, dump, enabled_control,
    ensure_emulator_root, exact_nested_body_visible, fs, has_save_state, installed_version,
    prove_directory, read_live_sqlite, send_tap, sleep, stopped_sqlite, visible_app_nodes,
    Duration, Node, Path, ACTIVITY, CONFIRM, PACKAGE, SAVE_BUDGET_MS,
};
use std::{env, time::Instant};

const SYSTEM: &str = "7391804025006101";
const AI: &str = "7391804025006102";
const MOVED: &str = "7391804025006103";
const CHILD: &str = "7391804025006104";
const CHILD_BODY: &str = "7391804025006105";
const CENT_ENTRY: &str = "7391804025006106";

fn cent_entry_receipt() -> String {
    format!("SELECT count(*) FROM current_snapshot s,
        json_each(s.app_data_json,'$.financeProfile.dailyLedgers') day,
        json_each(day.value,'$.expenses') e
        WHERE s.workspace_key='guest' AND json_extract(e.value,'$.name')='{CENT_ENTRY}'
        AND json_type(e.value,'$.amount')='integer' AND json_extract(e.value,'$.amount')=0
        AND json_type(e.value,'$.amountMinor')='integer' AND json_extract(e.value,'$.amountMinor')=1;")
}

// Create valid precision data through the signed app. Never seed or alter its
// SQL database; the independent query only proves the actual saved payload.
fn save_cent_expense(root: &Path) -> Result<(), String> {
    tap_control(&["风控"])?;
    let start = Instant::now();
    loop {
        if enabled_control(&visible_app_nodes(&dump()?), &["记支出"]).is_some() {
            break;
        }
        if start.elapsed() > Duration::from_secs(12) {
            return Err("Finance did not display the quick expense entry".into());
        }
        sleep(Duration::from_millis(200));
    }
    tap_control(&["记支出"])?;
    let view = dump()?;
    let mut fields: Vec<_> = visible_app_nodes(&view)
        .into_iter()
        .filter(|node| {
            node.class_name.ends_with("EditText")
                && node.enabled
                && node.bounds[2] - node.bounds[0] > 80
        })
        .collect();
    fields.sort_by_key(|node| node.bounds[1]);
    if fields.len() != 3 || !view.contains("支出项目") || !view.contains("金额") {
        return Err("Unexpected signed finance form; no fixture input attempted".into());
    }
    send_tap(&fields[0])?;
    cmd(&["shell", "input", "text", CENT_ENTRY])?;
    let edited = dump()?;
    let nodes = visible_app_nodes(&edited);
    if !nodes
        .iter()
        .any(|node| node.class_name.ends_with("EditText") && node.label == CENT_ENTRY)
    {
        return Err("Synthetic expense name was not committed".into());
    }
    let mut current: Vec<_> = nodes
        .into_iter()
        .filter(|node| node.class_name.ends_with("EditText") && node.enabled)
        .collect();
    current.sort_by_key(|node| node.bounds[1]);
    let amount = current
        .get(1)
        .ok_or("Finance amount is not visible while editing")?;
    send_tap(amount)?;
    cmd(&["shell", "input", "text", "0.01"])?;
    let entered = dump()?;
    let nodes = visible_app_nodes(&entered);
    if !nodes
        .iter()
        .any(|node| node.class_name.ends_with("EditText") && node.label == "0.01")
        || !nodes
            .iter()
            .any(|node| node.class_name.ends_with("EditText") && node.label == CENT_ENTRY)
    {
        return Err("Finance form did not retain the exact one-cent input".into());
    }
    tap_control(&["保存"])?;
    let start = Instant::now();
    while start.elapsed().as_millis() <= SAVE_BUDGET_MS {
        if read_live_sqlite(&cent_entry_receipt())?.trim() == "1" {
            capture(root, "one_cent_expense_durable");
            return Ok(());
        }
        sleep(Duration::from_millis(200));
    }
    Err("Saved finance fixture did not retain explicit zero yuan and exactly one cent".into())
}

fn receipt(after: bool) -> String {
    let target = if after { AI } else { SYSTEM };
    let history = if after {
        "AND json_extract(m.note,'$.revisions[0].label')='层级移动前'
         AND json_extract(m.note,'$.revisions[0].document.knowledge.parentId')=p.id"
    } else {
        ""
    };
    format!("WITH n AS (
      SELECT json_extract(j.value,'$.title') AS title, json_extract(j.value,'$.id') AS id,
      json_extract(j.value,'$.document.knowledge.parentId') AS parent,
      hex(CAST(COALESCE(json_extract(j.value,'$.document.blocks'),'[]') AS BLOB)) AS body,
      coalesce(json_extract(j.value,'$.document.knowledge.properties.__tenrate_container_kind.value'),'') AS kind,
      json_extract(j.value,'$.document.blocks[0].text') AS first_text,
      j.value AS note
      FROM current_snapshot s, json_each(s.app_data_json, '$.notes') j WHERE s.workspace_key='guest'
      AND json_extract(j.value,'$.deletedAtEpochMillis') IS NULL
      AND json_extract(j.value,'$.title') IN ('{SYSTEM}','{AI}','{MOVED}','{CHILD}')
    )
    SELECT m.id || '|' || c.id || '|' || m.body || '|' || c.body
    FROM n m, n c, n a, n p
    WHERE (SELECT count(*) FROM n)=4 AND m.title='{MOVED}' AND c.title='{CHILD}'
      AND a.title='{AI}' AND p.title='{SYSTEM}' AND a.parent=p.id AND p.parent IS NULL
      AND a.kind<>'folder' AND p.kind='folder' AND m.kind='folder'
      AND c.kind<>'folder' AND c.first_text='{CHILD_BODY}'
      AND json_array_length(c.note,'$.document.blocks')=1
      AND c.parent=m.id AND m.parent=CASE WHEN a.title='{target}' THEN a.id ELSE p.id END
      {history}
      AND p.id<>a.id AND m.id NOT IN (p.id,a.id,c.id) AND c.id NOT IN (p.id,a.id);")
}

fn exact_receipt(value: &str) -> bool {
    let fields = value.trim().split('|').collect::<Vec<_>>();
    value.trim().lines().count() == 1
        && fields.len() == 4
        && fields[..2].iter().all(|field| !field.is_empty())
        && fields[2..]
            .iter()
            .all(|field| field.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn tap_control(labels: &[&str]) -> Result<(), String> {
    let xml = dump()?;
    let nodes = visible_app_nodes(&xml);
    send_tap(
        enabled_control(&nodes, labels)
            .ok_or_else(|| format!("Missing unique enabled control: {labels:?}"))?,
    )
}

fn directory_is(parent: &str) -> Result<(), String> {
    for _ in 0..4 {
        if prove_directory(&dump()?, Some(parent)) {
            return Ok(());
        }
        sleep(Duration::from_millis(200));
    }
    Err("Expected the exact synthetic folder to be visibly open".into())
}

pub(super) fn require_hosted_fixture() -> Result<String, String> {
    if env::var("GITHUB_ACTIONS").as_deref() != Ok("true")
        || env::var("RUNNER_ENVIRONMENT").as_deref() != Ok("github-hosted")
        || !env::var("GITHUB_REPOSITORY")
            .is_ok_and(|s| s.eq_ignore_ascii_case("WehaoColion/TenRate"))
    {
        return Err("Knowledge move acceptance must run on the disposable hosted emulator".into());
    }
    let serial = cmd(&["get-serialno"])?;
    if !serial
        .trim()
        .strip_prefix("emulator-")
        .is_some_and(|p| p.parse::<u16>().is_ok())
        || cmd(&["emu", "avd", "name"])?.lines().next() != Some("test")
        || cmd(&["shell", "getprop", "ro.kernel.qemu"])?.trim() != "1"
        || !matches!(
            cmd(&["shell", "getprop", "ro.build.version.sdk"])?.trim(),
            "35" | "36"
        )
    {
        return Err("Unexpected device for the synthetic move fixture".into());
    }
    Ok(serial.trim().to_owned())
}

fn boot_id() -> Result<String, String> {
    let value = cmd(&["shell", "cat", "/proc/sys/kernel/random/boot_id"])?;
    let id = value.trim();
    if id.len() != 36
        || !id.bytes().enumerate().all(|(at, byte)| {
            if matches!(at, 8 | 13 | 18 | 23) {
                byte == b'-'
            } else {
                byte.is_ascii_hexdigit()
            }
        })
    {
        return Err("No exact Android boot identity".into());
    }
    Ok(id.to_owned())
}

fn locate_target() -> Result<(), String> {
    let xml = dump()?;
    let nodes = visible_app_nodes(&xml);
    if !nodes.iter().any(|node| node.label == "移动到") {
        return Err("Move dialog did not open".into());
    }
    let mut editors = nodes
        .iter()
        .filter(|node| node.class_name.ends_with("EditText") && node.enabled);
    let search: &Node = editors.next().ok_or("No target search field")?;
    if editors.next().is_some() {
        return Err("Target search is ambiguous".into());
    }
    send_tap(search)?;
    cmd(&["shell", "input", "text", AI])?;
    let target = format!("{SYSTEM} / {AI}");
    tap_control(&[&target])?;
    let xml = dump()?;
    let selected = format!("目标：知识目录 / {SYSTEM} / {AI}");
    if !visible_app_nodes(&xml)
        .iter()
        .any(|node| node.label == selected)
    {
        return Err("The exact nested target was not selected".into());
    }
    Ok(())
}

pub(super) fn run(root: &Path) -> Result<String, String> {
    let serial = require_hosted_fixture()?;
    cmd(&["wait-for-device"])?;
    let info = cmd(&["shell", "dumpsys", "package", PACKAGE])?;
    let version = installed_version(&info)?;
    if env::var("EXPECTED_KNOWLEDGE_MOVE_VERSION").as_deref() != Ok(version) {
        return Err(format!(
            "Installed APK did not match the required move-test version: {version}"
        ));
    }
    ensure_emulator_root()?;
    if cmd(&["get-serialno"])?.trim() != serial {
        return Err("Emulator transport changed".into());
    }
    let boot = boot_id()?;
    android_launcher_ready::await_home(root)?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    save_cent_expense(root)?;
    directory(root)?;
    for (title, folder) in [(SYSTEM, true), (AI, false), (MOVED, true), (CHILD, false)] {
        let step = root.join(format!("fixture_{title}"));
        fs::create_dir_all(&step).map_err(|error| error.to_string())?;
        create_node(&step, title, folder, true, || Ok(()))?;
        if title == CHILD {
            let xml = dump()?;
            let mut fields: Vec<_> = visible_app_nodes(&xml)
                .into_iter()
                .filter(|node| {
                    node.class_name.ends_with("EditText") && node.bounds[2] - node.bounds[0] > 80
                })
                .collect();
            fields.sort_by_key(|node| node.bounds[1]);
            if fields.len() != 2 {
                return Err(
                    "Synthetic child editor did not show unique body and title fields".into(),
                );
            }
            send_tap(&fields[1])?;
            cmd(&["shell", "input", "text", CHILD_BODY])?;
            let start = Instant::now();
            loop {
                let xml = dump()?;
                if start.elapsed().as_millis() > SAVE_BUDGET_MS {
                    return Err("Synthetic child body was not durably saved".into());
                }
                if exact_nested_body_visible(&xml, CHILD_BODY)
                    && has_save_state(&xml, "document_save_local_saved")
                {
                    break;
                }
                sleep(Duration::from_millis(150));
            }
            // Two BACK presses are not interchangeable: the first closes the
            // shown IME, the second goes back only if the editor still owns the route.
            cmd(&["shell", "input", "keyevent", "4"])?;
            if !prove_directory(&dump()?, Some(MOVED)) {
                tap_control(&["返回", "Back"])?;
            }
            directory_is(MOVED)?;
        } else if title == AI {
            tap_control(&["返回", "Back"])?;
            directory_is(SYSTEM)?;
        }
    }
    let before = read_live_sqlite(&receipt(false))?;
    let before = before.trim();
    if !exact_receipt(before) {
        return Err("Independent SQLite did not prove the original fixture tree".into());
    }
    tap_control(&["管理"])?;
    tap_control(&["移动"])?;
    locate_target()?;
    capture(root, "before_move_confirm");
    let start = Instant::now();
    tap_control(CONFIRM)?;
    let mut complete = false;
    while start.elapsed().as_millis() <= SAVE_BUDGET_MS {
        let xml = dump()?;
        if xml.contains("目录结构或本地资料校验未通过") {
            fs::write(root.join("move_validation_failed.xml"), &xml).map_err(|e| e.to_string())?;
            return Err("The legal sibling move still failed native validation".into());
        }
        if !xml.contains("移动到")
            && prove_directory(&xml, Some(MOVED))
            && read_live_sqlite(&receipt(true))?.trim() == before
            && start.elapsed().as_millis() <= SAVE_BUDGET_MS
        {
            complete = true;
            break;
        }
        sleep(Duration::from_millis(150));
    }
    if !complete {
        return Err(
            "Legal move did not produce matching UI and SQLite receipts in the save budget".into(),
        );
    }
    let elapsed = start.elapsed().as_millis();
    capture(root, "after_move_confirm");
    check_restart(root, before)?;
    if boot_id()? != boot {
        return Err("Emulator boot changed during the move fixture".into());
    }
    Ok(format!("PASS: Android {version} moved the existing folder and its descendant under the sibling knowledge page in {elapsed}ms; durable identities, the child body, pre-move history and unrelated one-cent expense survived force-stop and reopen."))
}

fn check_restart(root: &Path, expected: &str) -> Result<(), String> {
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    if stopped_sqlite(&receipt(true))? != expected || stopped_sqlite(&cent_entry_receipt())? != "1"
    {
        return Err("Moved data did not survive force-stop".into());
    }
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    directory(root)?;
    if prove_directory(&dump()?, Some(MOVED)) {
        tap_control(&["返回", "Back"])?;
    }
    if !prove_directory(&dump()?, Some(SYSTEM)) {
        tap_control(&[SYSTEM])?;
        directory_is(SYSTEM)?;
    }
    tap_control(&[AI])?;
    // A knowledge page opens its editor. Its expanded child panel owns the
    // moved folder row; the old parent must not be used to reopen the folder.
    for _ in 0..8 {
        let xml = dump()?;
        if enabled_control(&visible_app_nodes(&xml), &[MOVED]).is_some() {
            break;
        }
        sleep(Duration::from_millis(200));
    }
    tap_control(&[MOVED])?;
    directory_is(MOVED)?;
    if read_live_sqlite(&receipt(true))?.trim() != expected
        || read_live_sqlite(&cent_entry_receipt())?.trim() != "1"
    {
        return Err("App restart did not read the same moved state".into());
    }
    capture(root, "moved_folder_reopened");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_or_duplicate_receipts_are_not_success() {
        assert!(exact_receipt("folder|descendant||e4b8ad\n"));
        for bad in [
            "",
            "|descendant||",
            "folder||00|",
            "folder|descendant|ignored|01",
            "folder|child||\nfolder|child||",
        ] {
            assert!(!exact_receipt(bad));
        }
        assert!(receipt(false).contains(&format!("a.title='{SYSTEM}'")));
        assert!(receipt(true).contains(&format!("a.title='{AI}'")));
        assert!(receipt(true).contains("c.parent=m.id"));
        assert!(receipt(true).contains("a.kind<>'folder'"));
        assert!(receipt(true).contains("层级移动前"));
        assert!(receipt(true).contains(CHILD_BODY));
        assert!(!receipt(false).contains("层级移动前"));
    }
}
