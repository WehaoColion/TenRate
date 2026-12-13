//! Verify the fresh emulator's default layout and disposable ledger after the live reminder.
use super::{
    capture, cmd, dump, find_node, nodes, sleep, tap, tap_id, Duration, Node, Path, ACTIVITY,
    PACKAGE,
};

fn label(xml: &str, text: &str) -> Option<Node> {
    nodes(xml)
        .into_iter()
        .find(|n| n.text == text || n.description == text)
}

fn wait_for(root: &Path, name: &str, verify: impl Fn(&str) -> bool) -> Result<String, String> {
    for _ in 0..8 {
        if verify(&dump()?) {
            let xml = capture(root, name)?;
            if verify(&xml) {
                return Ok(xml);
            }
        }
        sleep(Duration::from_millis(350));
    }
    Err(format!("Expected screen state not observed: {name}"))
}

fn swipe(xml: &str, down: bool) -> Result<(), String> {
    let bounds = nodes(xml)
        .into_iter()
        .map(|n| n.bounds)
        .max_by_key(|b| (b[2] - b[0]) * (b[3] - b[1]))
        .ok_or("Missing window")?;
    let x = ((bounds[0] + bounds[2]) / 2).to_string();
    let y = |pct: i32| (bounds[1] + (bounds[3] - bounds[1]) * pct / 100).to_string();
    let (from, to) = if down { (y(70), y(34)) } else { (y(25), y(80)) };
    cmd(&["shell", "input", "swipe", &x, &from, &x, &to, "600"])?;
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

fn check_grid(root: &Path) -> Result<(), String> {
    let mut order = Vec::new();
    for step in 0..14 {
        let xml = capture(root, &format!("grid_{step:02}"))?;
        extend_order(&mut order, &visible_slots(&xml))?;
        if order.len() == 14 {
            break;
        }
        swipe(&xml, true)?;
    }
    println!("Observed timer dials in display order: {order:?}");
    if order.len() != 14 {
        return Err("Incomplete fourteen-slot evidence".into());
    }
    for _ in 0..12 {
        let xml = dump()?;
        if find_node(&xml, "focus_timer_pause").is_some() {
            return Ok(());
        }
        swipe(&xml, false)?;
    }
    Err("Could not return to the running work timer".into())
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

fn income(root: &Path, home: &str) -> Result<(), String> {
    tap_text(home, "风控")?;
    let panel = wait_for(root, "risk_empty", |x| label(x, "记收入").is_some())?;
    if income_visible(&panel) {
        return Err("Unexpected existing income on a fresh device".into());
    }
    tap_text(&panel, "记收入")?;
    let fields = |xml: &str| {
        nodes(xml)
            .into_iter()
            .filter(|node| node.editable)
            .collect::<Vec<_>>()
    };
    let form = wait_for(root, "risk_form", |x| {
        fields(x).len() >= 2 && x.contains("金额")
    })?;
    let mut inputs = fields(&form);
    inputs.sort_by_key(|n| n.bounds[1]);
    tap(&inputs[0])?;
    cmd(&["shell", "input", "text", "82731"])?;
    let named = wait_for(root, "risk_source", |x| {
        let inputs = fields(x);
        inputs.len() >= 2 && inputs.iter().any(|n| n.text.contains("82731"))
    })?;
    // The keyboard may have moved the amount field.
    let mut inputs = fields(&named);
    inputs.sort_by_key(|n| n.bounds[1]);
    let amount = inputs
        .iter()
        .find(|n| n.description.contains("金额") || n.text.contains("金额"))
        .unwrap_or(&inputs[1]);
    tap(amount)?;
    cmd(&["shell", "input", "text", "12.34"])?;
    let draft = wait_for(root, "risk_amount", |x| {
        fields(x).iter().any(|n| n.text.contains("12.34")) && label(x, "保存").is_some()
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
    wait_for(root, "board_chinese", |xml| {
        ["计时", "便签", "知识", "风控"]
            .iter()
            .all(|s| label(xml, s).is_some())
    })?;
    check_grid(root)?;
    tap_id(root, "focus_timer_pause")?;
    let paused = wait_for(root, "work_segment_ended", |x| {
        find_node(x, "focus_timer_resume").is_some()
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
