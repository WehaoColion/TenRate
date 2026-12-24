//! Sample the signed app without a recorder first. Keep the video independent of gfxinfo.
use super::{capture, cmd, find_node, nodes, PACKAGE};
use std::{fs, path::Path, thread::sleep, time::Duration};

fn reading(xml: &str, action: &str) -> Result<(u32, [i32; 4]), String> {
    let control = find_node(xml, action).ok_or_else(|| format!("Missing {action}"))?;
    for node in nodes(xml) {
        let mut parts = node.text.split(':');
        let mut field = || {
            let digits = parts.next()?;
            (digits.len() == 2).then(|| digits.parse::<u32>().ok()).flatten()
        };
        if let (Some(h), Some(m), Some(s)) = (field(), field(), field()) {
            if parts.next().is_none() && m < 60 && s < 60 && node.bounds[3] <= control.bounds[1] {
                return Ok((h * 3600 + m * 60 + s, control.bounds));
            }
        }
    }
    Err(format!("No visible elapsed time above {action}"))
}

#[derive(Debug)]
struct FrozenWindow<'a> {
    identity: Vec<&'a str>,
    header: &'a str,
    lines: Vec<&'a str>,
    // Capture is re-read only for an outstanding completion. Never remove a row.
    rows: Vec<(u64, u64, u64, u64)>, // timeline ID, intended vsync, flags, FrameCompleted
}

impl<'a> FrozenWindow<'a> {
    fn parse(raw: &'a str) -> Option<Self> {
        let (before, rest) = raw.split_once("---PROFILEDATA---")?;
        let (profile, after) = rest.split_once("---PROFILEDATA---")?;
        if after.contains("---PROFILEDATA---") { return None; } // ambiguous window
        let tags = ["** Graphics info for pid ", "Stats since:", "Window:", "Stats since:"];
        let identity: Vec<_> = before.lines().map(str::trim)
            .filter(|l| tags.iter().any(|t| l.starts_with(t))).collect();
        if identity.len() != tags.len() || !identity.iter().zip(tags).all(|(s, t)| s.starts_with(t)) {
            return None;
        }
        let mut lines = profile.trim().lines();
        let raw_header = lines.next()?;
        let header: Vec<_> = raw_header.split(',').map(str::trim).collect();
        let col = |s: &str| header.iter().position(|v| *v == s);
        let (id, intended, flags, completed) = (col("FrameTimelineVsyncId")?, col("IntendedVsync")?,
                                                col("Flags")?, col("FrameCompleted")?);
        let mut ids = std::collections::HashSet::new();
        let mut rows = Vec::new();
        let mut raw_rows = Vec::new();
        for l in lines.filter(|l| !l.trim().is_empty()) {
            let fields: Vec<_> = l.split(',').map(str::trim).collect();
            let n = |c: usize| fields.get(c)?.parse::<u64>().ok();
            let (id, t, flags, end) = (n(id)?, n(intended)?, n(flags)?, n(completed)?);
            if id == 0 || id >= i64::MAX as u64 || t == 0 || t >= i64::MAX as u64 ||
                end >= i64::MAX as u64 || (end != 0 && end < t) || !ids.insert(id) { return None; }
            rows.push((id, t, flags, end));
            raw_rows.push(l);
        }
        Some(Self { identity, rows, header: raw_header, lines: raw_rows })
    }

    fn one_open(&self, rendered: u32) -> bool {
        rendered > 0 && self.rows.len() as u64 == u64::from(rendered) + 1 &&
            self.rows.iter().filter(|r| r.3 == 0).count() == 1
    }

    fn prefix_preserved(&self, next: &Self) -> bool {
        // Never turn an evicted frame into a completed one or substitute a new clock tick.
        self.identity == next.identity && self.header == next.header && self.rows.len() <= next.rows.len()
            && self.rows.iter().zip(&next.rows).enumerate().all(|(i,(a,b))|
                (a.0,a.1,a.2) == (b.0,b.1,b.2) && (a.3 == 0 || self.lines[i] == next.lines[i]))
            && next.rows[self.rows.len().saturating_sub(1)..].windows(2)
                .all(|p| p[1].0 > p[0].0 && p[1].1 > p[0].1)
    }

    fn same(&self, next: &Self) -> bool {
        self.rows.len() == next.rows.len() && self.prefix_preserved(next)
    }

    fn original_budget(&self, settled: &Self) -> Result<(), String> {
        if !self.prefix_preserved(settled) { return Err("Incomplete scroll capture: original frame sequence changed".into()); }
        let count = u32::try_from(self.rows.len()).map_err(|e| e.to_string())?;
        // Original immutable end boundary, including every flagged or previously open row.
        // A later fast tick must not dilute its P95. The CALLER ALSO scores the full dump.
        let table = format!("---PROFILEDATA---\n{}\n{}\n---PROFILEDATA---",
            settled.header, settled.lines[..self.rows.len()].join("\n"));
        super::android_frame_timings::Samples::parse(&table).whole_scroll_budget(count)
    }
}

// Accept a settled global counter only for the exact same complete single-window table.
fn local_count(raw: &str) -> Option<usize> {
    let (before, _) = raw.split_once("---PROFILEDATA---")?;
    let mut lines = before.lines().map(str::trim).skip_while(|l| !l.starts_with("Window:"));
    lines.next()?;
    let mut totals = lines.filter_map(|l| l.strip_prefix("Total frames rendered:"));
    let local = totals.next()?.trim().parse::<usize>().ok()?;
    totals.next().is_none().then_some(local)
}

fn complete_profile(raw: &str) -> Option<&str> {
    let w = FrozenWindow::parse(raw)?;
    if w.rows.is_empty() || w.rows.iter().any(|row| row.3 == 0) || local_count(raw)? != w.rows.len() { return None; }
    Some(raw.split_once("---PROFILEDATA---")?.1.split_once("---PROFILEDATA---")?.0)
}

fn counter_lag(w: &FrozenWindow<'_>, raw: &str, global: u32) -> bool {
    global > 0 && w.rows.len() as u64 == u64::from(global) + 1 && complete_profile(raw).is_some()
}

fn metrics(root: &Path, name: &str) -> Result<(u32, super::android_frame_timings::Samples, String), String> {
    let raw = super::android_board_adb::text(name, &["shell", "dumpsys", "gfxinfo", PACKAGE, "framestats"])?;
    fs::write(root.join(format!("{name}_frames.txt")), &raw).map_err(|e| e.to_string())?;
    let metric = |prefix: &str| raw.lines().find_map(|line| {
        line.trim().strip_prefix(prefix)?.trim().split(|c: char| !c.is_ascii_digit()).next()?.parse::<u32>().ok()
    }).ok_or_else(|| format!("Missing gfxinfo {prefix}"));
    let frames = metric("Total frames rendered:")?;
    let janky = metric("Janky frames:")?;
    let p90 = metric("90th percentile:")?;
    println!("{name}: rendered={frames}, janky={janky}, p90={p90}ms");
    let samples = super::android_frame_timings::Samples::parse(&raw);
    let report = samples.report();
    fs::write(root.join(format!("{name}_durations.txt")), &report).map_err(|e| e.to_string())?;
    println!("{name}: {report}");
    Ok((frames, samples, raw))
}

pub fn running(root: &Path, started: &str) -> Result<(), String> {
    let (before, button) = reading(started, "focus_timer_pause")?;
    cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "reset"])?;
    sleep(Duration::from_secs(10));
    let (frames, _, _) = metrics(root, "timer_live")?;
    let ticked = capture(root, "03_timer_ticked")?;
    let (after, current) = reading(&ticked, "focus_timer_pause")?;
    println!("Running: {before}s -> {after}s, pause control {button:?} -> {current:?}");
    if after < before + 9 || current != button || frames < 5 {
        return Err("Timer stopped advancing or the pause target shifted during stationary ticks".into());
    }
    cmd(&["shell", "screenrecord", "--time-limit", "7", "--bit-rate", "6000000",
        "/sdcard/tenrate_timer_live.mp4"])?;
    cmd(&["pull", "/sdcard/tenrate_timer_live.mp4", &root.join("timer_live.mp4").to_string_lossy()])?;
    Ok(())
}

pub fn paused(root: &Path, paused: &str) -> Result<(), String> {
    let before = reading(paused, "focus_timer_resume")?;
    sleep(Duration::from_secs(3));
    let after = reading(&capture(root, "07_timer_still_paused")?, "focus_timer_resume")?;
    println!("Paused: {}s -> {}s", before.0, after.0);
    if before != after { return Err("Paused time or resume target changed".into()); }
    Ok(())
}

fn scroll_metrics(root: &Path) -> Result<(u32, super::android_frame_timings::Samples), String> {
    let (frames, samples, raw) = metrics(root, "timer_scroll")?;
    if let Some(first) = FrozenWindow::parse(&raw).filter(|w| (w.one_open(frames) && local_count(&raw) == Some(frames as usize)) || counter_lag(w, &raw, frames)) {
        let frozen_profile = complete_profile(&raw);
        let mut previous_raw = raw.clone();
        for i in 1..=3 {
            sleep(Duration::from_millis(60));
            let name = format!("timer_scroll_settle_{i}");
            let (count, next_samples, next_raw) = metrics(root, &name)?;
            let next = FrozenWindow::parse(&next_raw).ok_or("Incomplete scroll capture: invalid frame table or window identity")?;
            let previous = FrozenWindow::parse(&previous_raw).ok_or("Invalid previous capture")?;
            if !previous.prefix_preserved(&next) || !first.prefix_preserved(&next) {
                return Err("Incomplete scroll capture: source/reset, ordered original frames or completed timings changed".into());
            }
            if let Some(profile) = frozen_profile {
                if !first.same(&next) || complete_profile(&next_raw) != Some(profile) {
                    return Err("Incomplete scroll capture: completed single-window frame table changed".into());
                }
            }
            let added = next.rows.len() - first.rows.len();
            if next.rows.len() as u64 == u64::from(count) && complete_profile(&next_raw).is_some() {
                if added != 0 {
                    // Both windows must pass unchanged whole-window scoring. Save the full
                    // observed dump regardless of either verdict; never retake the gestures.
                    let original = first.original_budget(&next);
                    let expanded = next_samples.whole_scroll_budget(count);
                    let receipt = format!("original_rows={} all_rows={} original={original:?} all={expanded:?}\n", first.rows.len(), count);
                    fs::write(root.join("timer_scroll_settle_verdict.txt"), &receipt).map_err(|e| e.to_string())?;
                    println!("{receipt}");
                    original?;
                    expanded?;
                }
                for suffix in ["frames", "durations"] {
                    let canonical = root.join(format!("timer_scroll_{suffix}.txt"));
                    fs::copy(&canonical, root.join(format!("timer_scroll_initial_{suffix}.txt"))).map_err(|e| e.to_string())?;
                    fs::copy(root.join(format!("{name}_{suffix}.txt")), &canonical).map_err(|e| e.to_string())?;
                }
                return Ok((count, next_samples));
            }
            if !(next.one_open(count) && local_count(&next_raw) == Some(count as usize)) && !(frozen_profile.is_some() && count == frames) {
                return Err("Incomplete scroll capture: inconsistent completion counters".into());
            }
            let open: Vec<_> = next.rows.iter().filter(|r| r.3 == 0).map(|r| r.0).collect();
            println!("{name}: append_only={added}, outstanding_vsync_ids={open:?}");
            if i == 3 {
                return Err(format!("Incomplete scroll capture: {} original rows, {added} appended, outstanding vsync IDs {open:?}; whole-window P95 not verified", first.rows.len()));
            }
            previous_raw = next_raw;
        }
    }
    Ok((frames, samples)) // original gate rejects any unresolved row or count mismatch
}

fn animation_scales(root: &Path) -> Result<(), String> {
    let mut receipt = String::new();
    for key in ["window_animation_scale", "transition_animation_scale", "animator_duration_scale"] {
        super::android_board_adb::text(key, &["shell","settings","put","global",key,"1.0"])?;
        let observed = super::android_board_adb::text(key, &["shell","settings","get","global",key])?;
        receipt.push_str(&format!("{key}={}\n", observed.trim()));
        fs::write(root.join("timer_scroll_animation_scales.txt"), &receipt).map_err(|e| e.to_string())?;
        if observed.trim().parse::<f64>() != Ok(1.0) { return Err(format!("{key} not 1.0: {observed}")); }
    }
    Ok(())
}

pub fn scroll(root: &Path) -> Result<(), String> {
    animation_scales(root)?;
    let first = capture(root, "14_before_scroll")?;
    let (before, _) = reading(&first, "focus_timer_pause")?;
    let bounds = nodes(&first).into_iter().map(|n| n.bounds)
        .max_by_key(|b| (b[2] - b[0]) * (b[3] - b[1])).ok_or("Missing app window")?;
    let x = ((bounds[0] + bounds[2]) / 2).to_string();
    let y = |pct: i32| (bounds[1] + (bounds[3] - bounds[1]) * pct / 100).to_string();
    let (top, bottom) = (y(18), y(78));
    let swipe = |stage: &str, from: &str, to: &str| -> Result<(), String> {
        super::android_board_adb::text(stage, &["shell", "input", "swipe", &x, from, &x, to, "440"])?;
        sleep(Duration::from_millis(950));
        Ok(())
    };
    cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "reset"])?;
    for seq in 1..=2 { swipe(&format!("timer scroll outbound {seq}/2"), &bottom, &top)?; }
    let grid = capture(root, "15_scrolled_grid")?;
    if find_node(&grid, "focus_timer_pause").is_some() {
        return Err("The timer grid never scrolled past the focus controls".into());
    }
    for seq in 1..=3 { swipe(&format!("timer scroll return {seq}/3"), &top, &bottom)?; }
    let (rendered, samples) = scroll_metrics(root)?;
    let restored = capture(root, "16_after_scroll")?;
    let (after, _) = reading(&restored, "focus_timer_pause")?;
    if after <= before { return Err("Work timer stalled across grid scroll".into()); }
    println!("Work timer across grid scroll: {before}s -> {after}s");
    samples.whole_scroll_budget(rendered)
}

#[cfg(test)]
mod frozen_window_tests {
    use super::FrozenWindow;
    fn fixture(rows: &str) -> String {
        format!("** Graphics info for pid 7 [app] **\nStats since: 11ns\nWindow: main\nStats since: 10ns\n---PROFILEDATA---\nFlags,FrameTimelineVsyncId,IntendedVsync,FrameCompleted,\n{rows}\n---PROFILEDATA---\n")
    }
    #[test]
    fn local_count_can_witness_only_an_identical_complete_table() {
        let initial = fixture("0,1,100,105,\n0,2,110,155,").replace(
            "Window: main\nStats since: 10ns", "Window: main\nStats since: 10ns\nTotal frames rendered: 2");
        let w = FrozenWindow::parse(&initial).unwrap();
        assert!(super::counter_lag(&w, &initial, 1));
        assert!(!super::counter_lag(&w, &initial, 0));
        assert!(!super::counter_lag(&w, &initial, 2));
        for bad in [initial.replace("rendered: 2", "rendered: 1"),
            initial.replace("rendered: 2", "rendered: 2\nTotal frames rendered: 2"),
            initial.replace("110,155,", "110,0,")] {
            assert!(super::complete_profile(&bad).is_none());
        }
        let different = initial.replace("110,155,", "110,150,");
        assert_ne!(super::complete_profile(&initial), super::complete_profile(&different));
    }

    #[test]
    fn added_fast_tick_cannot_dilute_an_original_slow_frame_or_fill_a_hole() {
        // 18 fast + 1 slow: the original P95 is slow. Adding one fast frame would hide it.
        let mut rows: Vec<_> = (1..=19).map(|n| format!("0,{n},{},{},", n*100, if n == 7 {0} else {n*100+1})).collect();
        let a = fixture(&rows.join("\n"));
        let first = FrozenWindow::parse(&a).unwrap();
        rows.push("0,20,2000,2001,".into());
        let open = fixture(&rows.join("\n"));
        let growing = FrozenWindow::parse(&open).unwrap();
        assert!(first.prefix_preserved(&growing));
        assert!(first.original_budget(&growing).is_err());
        rows[6] = "0,7,700,16700701,".into();
        let settled = fixture(&rows.join("\n"));
        let next = FrozenWindow::parse(&settled).unwrap();
        assert!(super::super::android_frame_timings::Samples::parse(&settled).whole_scroll_budget(20).is_ok());
        assert!(first.original_budget(&next).unwrap_err().contains("16700001ns"));
        let completed = settled.replace("16700701", "16700700");
        assert!(first.original_budget(&FrozenWindow::parse(&completed).unwrap()).is_ok());
        for broken in [completed.replace("0,8,800,801,", "0,8,800,802,"), completed.replace("0,20,2000", "0,20,1899"),
            completed.replace("0,8,800", "0,99,800"), completed.replace("0,4,400,401,\n", ""), completed.replace("pid 7", "pid 9")] {
            assert!(!first.prefix_preserved(&FrozenWindow::parse(&broken).unwrap()));
        }
    }

    #[test]
    fn same_middle_completion_only() {
        let raw = fixture("0,1,100,105,\n1,2,110,0,\n0,3,120,140,");
        let first = FrozenWindow::parse(&raw).unwrap();
        assert!(first.one_open(2));
        assert!(!first.one_open(3));
        let complete = raw.replace("110,0,", "110,155,");
        let valid = FrozenWindow::parse(&complete).unwrap();
        assert!(first.same(&valid));
        assert!(!valid.one_open(2));
        for altered in [complete.replace("pid 7 ", "pid 8 "), complete.replace("11ns", "12ns"),
            complete.replace("10ns", "9ns"), complete.replace("main", "other"), complete.replace("1,2,110", "0,2,110"),
            complete.replace("100,105", "100,104"), complete.replace("0,3,120", "0,4,120"),
            complete.replace("0,1,100,105,\n", ""), complete.replace("1,2,110", "1,2,109")] {
            assert!(!first.same(&FrozenWindow::parse(&altered).unwrap()));
        }
        for broken in [raw.replace("0,3,120", "0,1,120"), raw.replace("110,0,", "110,50,"),
            raw.replace("110,0,", "110,9223372036854775807,"), raw.replace("110,0,", "110,x,"),
            raw.replace("Window: ", ""), raw.clone() + "---PROFILEDATA---"] {
            assert!(FrozenWindow::parse(&broken).is_none());
        }
    }
}
