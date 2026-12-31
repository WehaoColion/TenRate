//! Verify the fresh emulator's default layout and disposable ledger after the live reminder.
use super::{
    android_board_adb, android_fresh_hierarchy, cmd, find_node, fs, nodes, sleep, tap, tap_id,
    write_screenshot, Duration, Node, Path, ACTIVITY, PACKAGE,
};

fn board_dump(stage: &str) -> Result<String, String> {
    android_fresh_hierarchy::fresh_hierarchy_while(
        |args| android_board_adb::text(stage, args),
        "/sdcard/game_mode.xml",
        5,
        |error| !android_board_adb::is_terminal(error),
    )
}

pub(super) fn board_capture(root: &Path, name: &str) -> Result<String, String> {
    let xml = board_dump(&format!("{name}: hierarchy"))?;
    fs::write(root.join(format!("{name}.xml")), &xml).map_err(|e| e.to_string())?;
    let image = android_board_adb::output(&format!("{name}: PNG"), &["exec-out", "screencap", "-p"])?;
    write_screenshot(root, name, image)?;
    Ok(xml)
}

fn label(xml: &str, text: &str) -> Option<Node> {
    nodes(xml)
        .into_iter()
        .find(|n| n.text == text || n.description == text)
}

fn wait_for(root: &Path, name: &str, verify: impl Fn(&str) -> bool) -> Result<String, String> {
    let retain_input = name == "risk_source" || name == "risk_amount";
    let mut last_mismatch = None;
    for _ in 0..8 {
        let observed = board_dump(&format!("{name}: wait for state"))?;
        if verify(&observed) {
            let xml = board_capture(root, name)?;
            if verify(&xml) {
                return Ok(xml);
            }
            if retain_input { last_mismatch = Some(xml); }
        } else if retain_input {
            last_mismatch = Some(observed);
        }
        sleep(Duration::from_millis(350));
    }
    if let Some(xml) = last_mismatch {
        fs::write(root.join(format!("{name}.last_failed.xml")), xml).map_err(|e| e.to_string())?;
    }
    Err(format!("Expected screen state not observed: {name}"))
}

fn swipe(xml: &str, down: bool, step: &str) -> Result<(), String> {
    let bounds = nodes(xml)
        .into_iter()
        .map(|n| n.bounds)
        .max_by_key(|b| (b[2] - b[0]) * (b[3] - b[1]))
        .ok_or("Missing window")?;
    let x = ((bounds[0] + bounds[2]) / 2).to_string();
    let y = |pct: i32| (bounds[1] + (bounds[3] - bounds[1]) * pct / 100).to_string();
    let (from, to) = if down { (y(70), y(34)) } else { (y(25), y(80)) };
    let direction = if down { "down" } else { "up" };
    android_board_adb::text(&format!("{step}: swipe {direction}"), &["shell", "input", "swipe", &x, &from, &x, &to, "600"])?;
    sleep(Duration::from_millis(700));
    Ok(())
}

fn visible_slots(xml: &str) -> Vec<usize> {
    let mut dials = nodes(xml)
        .into_iter()
        .filter_map(|node| {
            let id: usize = node
                .description
                .strip_prefix("任务 ")?
                .strip_suffix(" 时钟")?
                .parse()
                .ok()?;
            Some((node.bounds[1], node.bounds[0], id))
        })
        .collect::<Vec<_>>();
    dials.sort_unstable();
    dials.into_iter().map(|(_, _, id)| id).collect()
}

fn extend_order(order: &mut Vec<usize>, visible: &[usize]) -> Result<(), String> {
    if visible.iter().any(|n| !(1..=14).contains(n))
        || visible.windows(2).any(|pair| pair[0] + 1 != pair[1])
    {
        return Err(format!("Unexpected timer slots: {visible:?}"));
    }
    for &slot in visible {
        if slot > order.len() + 1 {
            return Err(format!(
                "Gap in the board: {order:?} followed by {visible:?}"
            ));
        }
        if slot == order.len() + 1 {
            order.push(slot);
        }
    }
    Ok(())
}

// A sliver of the action row can be visible above the grid without its
// neighbouring 详情 button. Return to this run's full work panel before tapping.
fn work_panel(xml: &str, action: &str) -> Option<([i32; 4], [i32; 4])> {
    super::require_selected(xml, super::MODE_WORK_ID).ok()?;
    Some((find_node(xml, action)?.bounds, label(xml, "详情")?.bounds))
}

fn check_grid(root: &Path, initial: &str) -> Result<(), String> {
    let expected = work_panel(initial, "focus_timer_pause")
        .ok_or("Missing initial running work panel or 详情")?;
    let mut order = Vec::new();
    for step in 0..14 {
        let name = format!("grid_{step:02}");
        let xml = board_capture(root, &name)?;
        extend_order(&mut order, &visible_slots(&xml))?;
        if order.len() == 14 {
            break;
        }
        swipe(&xml, true, &name)?;
    }
    println!("Observed timer dials in display order: {order:?}");
    if order.len() != 14 {
        return Err("Incomplete fourteen-slot evidence".into());
    }
    for step in 0..12 {
        let name = format!("return_to_timer_{step:02}");
        let xml = board_dump(&format!("{name}: hierarchy"))?;
        if work_panel(&xml, "focus_timer_pause") == Some(expected) {
            return Ok(());
        }
        swipe(&xml, false, &name)?;
    }
    Err("Could not restore the running work panel and 详情 at the initial position".into())
}

fn income_visible(xml: &str) -> bool {
    nodes(xml).iter().any(|n| {
        let line = n.text.replace([' ', '\u{a0}'], "");
        line.starts_with("收入¥12.34·支出") || line.starts_with("收入￥12.34·支出")
    })
}

fn tap_text(xml: &str, text: &str) -> Result<(), String> {
    tap(&label(xml, text).ok_or_else(|| format!("Missing visible control {text}"))?)
}

fn income_field(xml: &str, id: &str) -> Option<Node> {
    let qualified = format!("{PACKAGE}:id/{id}");
    let mut matched = nodes(xml).into_iter().filter(|n| n.editable && (n.resource_id == id || n.resource_id == qualified));
    let first = matched.next()?;
    if matched.next().is_some() { None } else { Some(first) }
}

fn exact_income_field(xml: &str, id: &str, expected: &str) -> bool {
    income_field(xml, id).is_some_and(|n| n.text == expected)
}

#[test]
fn income_gate_requires_the_exact_editable_and_exact_bytes() {
    let field = |id: &str, value: &str| format!(r#"<node package="{PACKAGE}" enabled="true" class="android.widget.EditText" resource-id="{id}" text="{value}" bounds="[1,1][10,10]" />"#);
    let id = "finance_income_source";
    let good = field(id, "82731");
    assert!(exact_income_field(&good, id, "82731"));
    assert!(exact_income_field(&field(&format!("{PACKAGE}:id/{id}"), "82731"), id, "82731"));
    for bad in [field(id,"2731"), field(id,"1827319"), field("finance_income_amount","82731"),
        format!("{}{}", good, good), good.replace("android.widget.EditText","android.widget.TextView"),
        good.replace(PACKAGE,"other.app"), good.replace("enabled=\"true\"","enabled=\"false\"")] {
        assert!(!exact_income_field(&bad, id, "82731"));
    }
}

// Confirm the focus transition before sending an irreversible text batch.
// A slow IME can focus the target after tap() returns. Never retry input.
fn focused_empty_income(xml: &str, id: &str) -> bool {
    exact_income_field(xml, id, "") &&
        xml.split("<node ").skip(1).filter_map(|n| n.split_once('>').map(|v| v.0)).any(|head|
            super::attr(head, "package") == PACKAGE &&
            super::attr(head, "class") == "android.widget.EditText" &&
            super::attr(head, "enabled") == "true" &&
            super::attr(head, "resource-id").rsplit('/').next() == Some(id) &&
            super::attr(head, "focused") == "true")
}

fn income(root: &Path, home: &str) -> Result<(), String> {
    tap_text(home, "风控")?;
    let panel = wait_for(root, "risk_empty", |x| label(x, "记收入").is_some())?;
    if income_visible(&panel) {
        return Err("Unexpected existing income on a fresh device".into());
    }
    tap_text(&panel, "记收入")?;
    let form = wait_for(root, "risk_form", |x| {
        income_field(x, "finance_income_source").is_some() && income_field(x, "finance_income_amount").is_some()
    })?;
    tap(&income_field(&form, "finance_income_source").ok_or("Missing income source")?)?;
    wait_for(root, "income_source_focused", |x| focused_empty_income(x, "finance_income_source"))?;
    cmd(&["shell", "input", "text", "82731"])?;
    let named = wait_for(root, "risk_source", |x| exact_income_field(x, "finance_income_source", "82731"))?;
    // Re-read the actual amount editable after IME layout, not its old bounds.
    tap(&income_field(&named, "finance_income_amount").ok_or("Missing income amount")?)?;
    wait_for(root, "income_amount_focused", |x| {
        focused_empty_income(x, "finance_income_amount") && exact_income_field(x, "finance_income_source", "82731")
    })?;
    cmd(&["shell", "input", "text", "12.34"])?;
    let draft = wait_for(root, "risk_amount", |x| {
        exact_income_field(x, "finance_income_source", "82731")
            && exact_income_field(x, "finance_income_amount", "12.34") && label(x, "保存").is_some()
    })?;
    tap_text(&draft, "保存")?;
    wait_for(root, "risk_saved", income_visible)?;
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    let restored = wait_for(root, "risk_restart", |x| {
        income_visible(x)
            || find_node(x, "game_timer_mode_work").is_some() && label(x, "风控").is_some()
    })?;
    if !income_visible(&restored) {
        tap_text(&restored, "风控")?;
    }
    wait_for(root, "risk_reopened", income_visible)?;
    println!("Verified daily income of 12.34 after process restart");
    Ok(())
}

pub fn exercise(root: &Path) -> Result<(), String> {
    let initial = wait_for(root, "board_chinese", |xml| {
        ["计时", "便签", "知识", "风控"]
            .iter()
            .all(|s| label(xml, s).is_some())
    })?;
    check_grid(root, &initial)?;
    tap_id(root, "focus_timer_pause")?;
    let paused = wait_for(root, "work_segment_ended", |x| {
        work_panel(x, "focus_timer_resume").is_some()
    })?;
    tap_text(&paused, "详情")?;
    let detail = wait_for(root, "slot_detail", |x| label(x, "格子详情").is_some())?;
    tap_text(&detail, "返回")?;
    let home = wait_for(root, "detail_closed", |x| {
        label(x, "格子详情").is_none() && find_node(x, "focus_timer_resume").is_some()
    })?;
    income(root, &home)
}

#[test]
fn overlapping_windows_cannot_mask_a_reorder_or_a_missing_slot() {
    let mut order = vec![1, 2];
    extend_order(&mut order, &[1, 2, 3, 4]).unwrap();
    assert_eq!(order, [1, 2, 3, 4]);
    assert!(extend_order(&mut order, &[6, 7]).is_err());
    assert!(extend_order(&mut order, &[4, 3]).is_err());
}

#[test]
fn returning_to_work_requires_the_action_row_and_detail_in_their_original_positions() {
    let node = |attrs: &str| format!(r#"<node package="{PACKAGE}" enabled="true" {attrs}/>"#);
    let work = node(r#"resource-id="game_timer_mode_work" checkable="true" checked="true" content-desc="工作" bounds="[517,699][664,825]""#);
    let game = node(r#"resource-id="game_timer_mode_game" checkable="true" checked="false" content-desc="游戏" bounds="[664,699][811,825]""#);
    let pause = node(r#"resource-id="focus_timer_pause" bounds="[137,1090][524,1227]""#);
    let detail = node(r#"text="详情" bounds="[744,1133][819,1185]""#);
    let top = format!("{work}{game}{pause}{detail}");
    let panel = |xml: &str| work_panel(xml, "focus_timer_pause");
    let expected = panel(&top).unwrap();
    let clipped = pause.replace("[137,1090][524,1227]", "[137,128][524,140]");
    assert!(find_node(&clipped, "focus_timer_pause").is_some());
    assert_eq!(panel(&clipped), None);
    assert_eq!(panel(&format!("{work}{game}{pause}")), None);
    assert_eq!(panel(&format!("{pause}{detail}")), None);
    assert_ne!(panel(&format!("{work}{game}{clipped}{detail}")), Some(expected));
    assert_ne!(panel(&top.replace("744,1133", "744,1140")), Some(expected));
    assert_eq!(panel(&top.replace("checked=\"true\"", "checked=\"false\"")), None);
    let resumed = top.replace("focus_timer_pause", "focus_timer_resume");
    assert!(panel(&resumed).is_none());
    assert_eq!(work_panel(&resumed, "focus_timer_resume"), Some(expected));
}
