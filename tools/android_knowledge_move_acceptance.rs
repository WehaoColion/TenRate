//! Supplemental signed-device probe for a legal move into a sibling knowledge page.
//! It creates one synthetic fixture through the app and never retries a write.
use super::{
    android_launcher_ready, attr, capture, cmd, create_node, directory, dump, enabled_control,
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
    format!(
        "WITH matched AS (
        SELECT day.key AS day_key, e.value AS expense
        FROM current_snapshot s,
        json_each(s.app_data_json,'$.financeProfile.dailyLedgers') day,
        json_each(day.value,'$.expenses') e
        WHERE s.workspace_key='guest' AND json_extract(e.value,'$.name')='{CENT_ENTRY}'
    )
    SELECT hex(CAST(day_key AS BLOB)) || '|' || hex(CAST(expense AS BLOB))
    FROM matched WHERE (SELECT count(*) FROM matched)=1
    AND length(json_extract(expense,'$.id'))>0
    AND coalesce(json_extract(expense,'$.deletedAtEpochMillis'),0)=0
    AND json_type(expense,'$.amount')='integer' AND json_extract(expense,'$.amount')=0
    AND json_type(expense,'$.amountMinor')='integer' AND json_extract(expense,'$.amountMinor')=1;"
    )
}

fn exact_cent_receipt(value: &str) -> bool {
    value.split_once('|').is_some_and(|(day, entry)| {
        day.len() == 20
            && entry.len() >= 2
            && entry.len() % 2 == 0
            && day
                .bytes()
                .chain(entry.bytes())
                .all(|b| b.is_ascii_hexdigit())
    })
}

fn wait_then_tap(labels: &[&str]) -> Result<(), String> {
    let start = Instant::now();
    loop {
        if let Some(control) = enabled_control(&visible_app_nodes(&dump()?), labels) {
            return send_tap(control);
        }
        if start.elapsed() >= Duration::from_secs(12) {
            return Err(format!(
                "Timed out waiting for unique enabled control: {labels:?}"
            ));
        }
        sleep(Duration::from_millis(160));
    }
}

fn focused_field_is(xml: &str, ordinal: usize, expected: &str) -> bool {
    let mut fields = xml
        .split("<node ")
        .skip(1)
        .filter_map(|entry| {
            let node = entry.split('>').next()?;
            if attr(node, "package") != PACKAGE
                || attr(node, "enabled") != "true"
                || !attr(node, "class").ends_with("EditText")
            {
                return None;
            }
            let bounds = attr(node, "bounds")
                .split(|c: char| !c.is_ascii_digit() && c != '-')
                .filter(|part| !part.is_empty())
                .map(str::parse::<i32>)
                .collect::<Result<Vec<_>, _>>()
                .ok()?;
            let [left, top, right, bottom] = <[i32; 4]>::try_from(bounds).ok()?;
            if right - left <= 80 || bottom <= top {
                return None;
            }
            Some((
                top,
                left,
                attr(node, "focused") == "true",
                attr(node, "text"),
            ))
        })
        .collect::<Vec<_>>();
    fields.sort_by_key(|field| (field.0, field.1));
    fields.iter().filter(|field| field.2).count() == 1
        && fields
            .get(ordinal)
            .is_some_and(|field| field.2 && field.3 == expected)
}

fn input_confirmed(ordinal: usize, value: &str, chunk_bytes: usize) -> Result<(), String> {
    if !value.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        || value.is_empty()
        || chunk_bytes == 0
    {
        return Err("Fixture input must be known ASCII digits or a decimal".into());
    }
    let await_field = |expected: &str| -> Result<(), String> {
        let start = Instant::now();
        loop {
            if focused_field_is(&dump()?, ordinal, expected) {
                return Ok(());
            }
            if start.elapsed() > Duration::from_secs(5) {
                return Err("Fixture field focus or committed text was not proved; no input replay attempted".into());
            }
            sleep(Duration::from_millis(130));
        }
    };
    await_field("")?;
    for start in (0..value.len()).step_by(chunk_bytes) {
        let end = (start + chunk_bytes).min(value.len());
        cmd(&["shell", "input", "text", &value[start..end]])?;
        await_field(&value[..end])?;
    }
    Ok(())
}

// Create valid precision data through the signed app. Never seed or alter its
// SQL database; the independent query only proves the actual saved payload.
fn save_cent_expense(root: &Path) -> Result<String, String> {
    wait_then_tap(&["风控"])?;
    wait_then_tap(&["记支出"])?;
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
    input_confirmed(0, CENT_ENTRY, 4)?;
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
    input_confirmed(1, "0.01", 4)?;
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
        let receipt = read_live_sqlite(&cent_entry_receipt())?.trim().to_owned();
        if exact_cent_receipt(&receipt) {
            capture(root, "one_cent_expense_durable");
            return Ok(receipt);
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
    SELECT p.id || '|' || a.id || '|' || m.id || '|' || c.id || '|' || m.body || '|' || c.body
    FROM n m, n c, n a, n p
    WHERE (SELECT count(*) FROM n)=4 AND m.title='{MOVED}' AND c.title='{CHILD}'
      AND a.title='{AI}' AND p.title='{SYSTEM}' AND a.parent=p.id AND p.parent IS NULL
      AND a.kind<>'folder' AND p.kind='folder' AND m.kind='folder'
      AND json_extract(a.note,'$.document.knowledge.database') IS NULL
      AND c.kind<>'folder' AND c.first_text='{CHILD_BODY}'
      AND json_array_length(c.note,'$.document.blocks')=1
      AND c.parent=m.id AND m.parent=CASE WHEN a.title='{target}' THEN a.id ELSE p.id END
      {history}
      AND p.id<>a.id AND m.id NOT IN (p.id,a.id,c.id) AND c.id NOT IN (p.id,a.id);")
}

fn exact_receipt(value: &str) -> bool {
    let fields = value.trim().split('|').collect::<Vec<_>>();
    value.trim().lines().count() == 1
        && fields.len() == 6
        && fields[..4].iter().all(|field| !field.is_empty())
        && fields[4..].iter().all(|field| {
            !field.is_empty()
                && field.len() % 2 == 0
                && field.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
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
    input_confirmed(0, AI, 4)?;
    let target = format!("{SYSTEM} / {AI}");
    wait_then_tap(&[&target])?;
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
    let cent_before = save_cent_expense(root)?;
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
            input_confirmed(1, CHILD_BODY, 4)?;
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
            && read_live_sqlite(&cent_entry_receipt())?.trim() == cent_before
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
    check_restart(root, before, &cent_before)?;
    if boot_id()? != boot {
        return Err("Emulator boot changed during the move fixture".into());
    }
    Ok(format!("PASS: Android {version} moved the existing folder and its descendant under the sibling knowledge page in {elapsed}ms; durable identities, the child body, pre-move history and unrelated one-cent expense survived force-stop and reopen."))
}

fn check_restart(root: &Path, expected: &str, cent_before: &str) -> Result<(), String> {
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    if stopped_sqlite(&receipt(true))? != expected
        || stopped_sqlite(&cent_entry_receipt())? != cent_before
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
        || read_live_sqlite(&cent_entry_receipt())?.trim() != cent_before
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
    fn focus_receipt_rejects_wrong_field_stale_value_and_ambiguous_focus() {
        let field = |who: &str, focus: bool, top: i32, value: &str| {
            format!(
                r#"<node package="{who}" enabled="true" class="android.widget.EditText" focused="{focus}" text="{value}" bounds="[12,{top}][500,{}]"/>"#,
                top + 40
            )
        };
        let title = field(PACKAGE, false, 100, "7391804025");
        let body = field(PACKAGE, true, 200, "0.01");
        let screen = format!("{title}{body}{}", field("other.app", true, 300, "off-app"));
        assert!(focused_field_is(&screen, 1, "0.01"));
        assert!(!focused_field_is(&screen, 0, "0.01"));
        assert!(!focused_field_is(&screen, 1, "0.0"));
        assert!(!focused_field_is(
            &format!("{body}{}", field(PACKAGE, true, 100, "other")),
            1,
            "0.01"
        ));
    }

    #[test]
    fn cent_receipt_requires_single_hex_pair() {
        assert!(exact_cent_receipt("323032362D31322D3135|7B7D"));
        for bad in [
            "",
            "||",
            "323032362D31322D3135|",
            "323032362D31322D3135|7B7",
            "323032362D31322D3135|7B7D|7B",
        ] {
            assert!(!exact_cent_receipt(bad));
        }
    }

    #[test]
    fn malformed_or_duplicate_receipts_are_not_success() {
        assert!(exact_receipt(
            "system|target|folder|descendant|5B5D|e4b8ad\n"
        ));
        for bad in [
            "",
            "|target|folder|descendant|5B5D|e4b8ad",
            "system|target|folder||5B5D|e4b8ad",
            "system|target|folder|descendant||e4b8ad",
            "system|target|folder|descendant|5B5D|e4b8a",
            "system|target|folder|descendant|5B5D|e4b8aX",
            "system|target|folder|descendant|5B5D|e4b8ad\nsystem|target|folder|descendant|5B5D|e4b8ad",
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
