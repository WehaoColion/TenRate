//! Unscored, disposable AVD only. Trace two extra swipes per state AFTER the
//! uninstrumented matrix. Retain actual SurfaceFrame tokens, not inferred FPS.
#[path = "android_timer_scheduler.rs"]
mod scheduler;

use super::{
    android_owner_buffer_proof::{fields, Field},
    android_release_identity::installed_version,
    nodes, seconds, sleep, Device, Duration, Identity, Instant, Path, Reading, Rect, State, Viewport, PACKAGE,
    PAUSE, RESUME, SETTLE, WORK,
};
use std::{collections::BTreeSet, fs};

const START: &str = "focus_timer_start";
const TRACE_SECONDS: u64 = 10;
const CONFIG: &str = r#"
buffers { size_kb: 16384 fill_policy: DISCARD }
data_sources { config { name: "android.surfaceflinger.frametimeline" } }
data_sources { config { name: "linux.process_stats" process_stats_config { scan_all_processes_on_start: true } } }
data_sources { config {
  name: "linux.ftrace"
  ftrace_config {
    compact_sched { enabled: false }
    ftrace_events: "sched/sched_switch"
    ftrace_events: "sched/sched_waking"
    atrace_categories: "gfx"
    atrace_categories: "view"
    atrace_categories: "input"
    atrace_apps: "com.ofairyo.gridtimer"
  }
} }
"#;

fn initial_control(xml: &str) -> Option<Rect> {
    let ns = nodes(xml);
    let controls: Vec<_> = ns
        .iter()
        .filter(|n| matches!(n.id, START | PAUSE | RESUME))
        .collect();
    let [button] = controls.as_slice() else {
        return None;
    };
    if button.id != START
        || !ns.iter().any(|n| n.id == WORK && n.checked)
        || ns.iter().any(|n| n.id == "game_timer_mode_game" && n.checked)
    {
        return None;
    }
    let times: Vec<_> = ns
        .iter()
        .filter(|n| n.bounds[3] <= button.bounds[1])
        .filter_map(|n| seconds(n.text))
        .collect();
    let viewport = Viewport::parse(&ns).ok()?;
    (times == [0] && viewport.slots.first()?.0 == 1).then_some(button.bounds)
}

pub(super) fn start_fixture(device: &Device<'_>, version: &str) -> Result<(), String> {
    // Identity::read has already checked emulator, API, package SHA, locale and 1x scales.
    if installed_version(&device.shell(&["dumpsys", "package", PACKAGE])?)? != version {
        return Err("Fixture version mismatch".into());
    }
    for _ in 0..6 {
        if let Some([l, t, r, b]) = initial_control(&device.tree()?) {
            device.shell(&[
                "input",
                "tap",
                &((l + r) / 2).to_string(),
                &((t + b) / 2).to_string(),
            ])?;
            sleep(Duration::from_secs(2));
            return Ok(()); // No tap retry; the caller requires a real running panel.
        }
        sleep(SETTLE);
    }
    Err("Expected a fresh zeroed Work timer. No existing session will be started.".into())
}

fn vsync_ids(raw: &str) -> Result<BTreeSet<u64>, String> {
    let blocks: Vec<_> = raw.split("---PROFILEDATA---").collect();
    let [_, body, _] = blocks.as_slice() else {
        return Err("Expected one timer frame ring".into());
    };
    let mut lines = body.trim().lines();
    let index = lines
        .next()
        .and_then(|line| {
            line.split(',')
                .position(|col| col.trim() == "FrameTimelineVsyncId")
        })
        .ok_or("No FrameTimelineVsyncId")?;
    let mut ids = BTreeSet::new();
    for row in lines {
        let id = row
            .split(',')
            .nth(index)
            .and_then(|s| s.trim().parse::<u64>().ok())
            .filter(|n| *n > 0 && *n < i64::MAX as u64)
            .ok_or("Invalid vsync token")?;
        if !ids.insert(id) {
            return Err("Ambiguous vsync token".into());
        }
    }
    if ids.is_empty() {
        return Err("No measured trace-window frames".into());
    }
    Ok(ids)
}

// Perfetto Trace.packet = 1, TracePacket.ftrace_events = 1,
// TracePacket.frame_timeline_event = 76, actual_surface_frame_start = 4.
// A token can be shared by layers. Keep each event; do not add overlapping times
// or infer actual display duration from a SurfaceFrame's start packet.
fn correlate(trace: &[u8], pid: u64, ids: &BTreeSet<u64>) -> Result<(String, BTreeSet<u64>, usize), String> {
    let mut matched = BTreeSet::new();
    let mut switches = 0;
    let mut csv = String::from("app_pid,frame_timeline_vsync_id,display_token,jank_type_bits\n");
    fields(trace, |tag, field| {
        let (1, Field::Bytes(packet)) = (tag, field) else {
            return Err("Bad trace packet".into());
        };
        fields(packet, |id, payload| {
            match (id, payload) {
                (1, Field::Bytes(bundle)) => fields(bundle, |id, payload| {
                    match (id, payload) {
                        (2, Field::Bytes(event)) => fields(event, |id, payload| {
                            if matches!((id, payload), (4 | 487, Field::Bytes(_))) {
                                switches += 1;
                            }
                            Ok(())
                        })?,
                        (3, Field::Number(lost)) if lost != 0 => return Err("Ftrace events lost".into()),
                        _ => {}
                    }
                    Ok(())
                })?,
                (76, Field::Bytes(timeline)) => fields(timeline, |id, frame| {
                    if let (4, Field::Bytes(start)) = (id, frame) {
                        let (mut owner, mut token, mut display, mut bits) =
                            (0, 0, String::new(), String::new());
                        fields(start, |id, value| {
                            if let Field::Number(v) = value {
                                match id {
                                    2 => token = v,
                                    3 => display = v.to_string(),
                                    4 => owner = v,
                                    9 => bits = v.to_string(),
                                    _ => {}
                                }
                            }
                            Ok(())
                        })?;
                        if owner == pid && ids.contains(&token) {
                            matched.insert(token);
                            csv.push_str(&format!("{pid},{token},{display},{bits}\n"));
                        }
                    }
                    Ok(())
                })?,
                _ => {}
            }
            Ok(())
        })
    })?;
    if matched.is_empty() || switches == 0 {
        return Err("Missing matched app SurfaceFrames or scheduler events".into());
    }
    Ok((csv, matched, switches))
}

pub(super) fn record_pair(
    device: &Device<'_>,
    identity: &Identity,
    root: &Path,
    top: &Reading,
) -> Result<(), String> {
    let config = format!("duration_ms: {}\n{CONFIG}", TRACE_SECONDS * 1000);
    fs::write(root.join("trace.pbtxt"), &config).map_err(|e| e.to_string())?;
    let pid = identity.process.parse::<u64>().map_err(|e| e.to_string())?;
    let mut first = None::<Viewport>;
    let mut controlled = true;
    let mut summary = String::from("state,gesture_ms,frames,matched_vsync_ids,sched_switches,slots_landed\n");
    for state in [State::Running, State::Paused] {
        device.switch(State::Running, state)?;
        let before = device.top(state)?;
        if !top.same_position(&before) {
            return Err("Unexpected trace start geometry".into());
        }
        let name = state.name();
        let remote = format!(
            "/data/misc/perfetto-traces/tenrate-{}-{name}.pftrace",
            std::process::id()
        );
        // All shell fragments below are fixed strings or a numeric process ID.
        let start = Instant::now();
        device.shell(&[&format!(
            "printf '%s' '{config}' | perfetto --background-wait --txt -c - -o {remote}"
        )])?;
        let path = root.join(format!("trace_{name}_gfxinfo.txt"));
        let metrics = device.collect(&path, || device.swipe(before.viewport.window, true, 2))?;
        let covered = start.elapsed() < Duration::from_secs(TRACE_SECONDS);
        sleep(Duration::from_secs(TRACE_SECONDS + 2).saturating_sub(start.elapsed()));
        let local = root.join(format!("{name}.pftrace"));
        device.command(
            "read finite timer trace",
            &["pull", &remote, &local.to_string_lossy()],
        )?;
        let moved = Viewport::scrolled(&device.tree()?)?;
        device.swipe(before.viewport.window, false, 3)?;
        before.check_phase(&device.top(state)?, state)?;
        if moved.window != before.viewport.window || first.as_ref().is_some_and(|v| !v.matches(&moved)) {
            controlled = false;
        }
        if first.is_none() {
            first = Some(moved.clone());
        }
        let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let ids = vsync_ids(&raw)?;
        let bytes = fs::read(local).map_err(|e| e.to_string())?;
        let (csv, matched_ids, switches) = correlate(&bytes, pid, &ids)?;
        let matched = matched_ids.len();
        fs::write(root.join(format!("{name}_events.csv")), csv).map_err(|e| e.to_string())?;
        // Diagnostic only. Never drop a frame or substitute a resampled time
        // for the original trace integrity and uninstrumented acceptance checks.
        match scheduler::report(&bytes, pid, &raw, &matched_ids) {
            Ok(report) => fs::write(root.join(format!("{name}_scheduler.csv")), report)
                .map_err(|e| e.to_string())?,
            Err(error) => eprintln!("No guest scheduler breakdown for {name}: {error}"),
        }
        summary.push_str(&format!(
            "{name},{},{},{matched},{switches},{}\n",
            metrics.workload_ms,
            ids.len(),
            moved.anchor()
        ));
        println!(
            "Unscored trace {name}: matched {matched}/{} vsync IDs, {switches} scheduler switches",
            ids.len()
        );
        controlled &=
            covered && metrics.retained == metrics.frames && metrics.missing == 0 && ids.len() == matched;
    }
    device.switch(State::Paused, State::Running)?;
    fs::write(root.join("trace_observations.csv"), summary).map_err(|e| e.to_string())?;
    if !controlled || &Identity::read(device, &identity.version, &identity.apk_sha)? != identity {
        return Err("Trace pair incomplete: timing, token coverage, landing or identity mismatch".into());
    }
    fs::write(
        root.join("trace_complete.txt"),
        "Unscored trace pair only; not an acceptance verdict.\n",
    )
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(tag: u64, body: &[u8]) -> Vec<u8> {
        let key = tag * 8 + 2;
        let mut raw = if key < 128 {
            vec![key as u8]
        } else {
            vec![(key as u8) | 128, (key >> 7) as u8]
        };
        raw.push(body.len().try_into().unwrap());
        raw.extend(body);
        raw
    }

    #[test]
    fn app_surface_start_requires_same_pid_and_measured_token_plus_sched() {
        let frame = |token, pid| bytes(1, &bytes(76, &bytes(4, &[16, token, 24, 33, 32, pid, 72, 64])));
        let switches = bytes(1, &bytes(1, &bytes(2, &bytes(4, &[8, 1]))));
        let ids = BTreeSet::from([10, 11]);
        let data = [
            switches.clone(),
            frame(10, 5),
            frame(10, 5),
            frame(11, 6),
            frame(12, 5),
        ]
        .concat();
        let (csv, matched, count) = correlate(&data, 5, &ids).unwrap();
        assert_eq!((matched, count), (BTreeSet::from([10]), 1));
        assert_eq!(csv.lines().skip(1).collect::<Vec<_>>(), ["5,10,33,64"; 2]);
        assert!(correlate(&data, 7, &ids).is_err());
        assert!(correlate(&frame(10, 5), 5, &ids).is_err());
        assert!(correlate(&data[..data.len() - 1], 5, &ids).is_err());
        assert!(correlate(&[data, bytes(1, &bytes(1, &[24, 1]))].concat(), 5, &ids).is_err());
    }

    #[test]
    fn one_complete_ring_with_valid_token_ids_only() {
        let raw = "---PROFILEDATA---\nFlags,FrameTimelineVsyncId,\n0,13,\n0,15,\n---PROFILEDATA---\n";
        assert_eq!(vsync_ids(raw).unwrap(), BTreeSet::from([13, 15]));
        for bad in ["13", "-1", "0", "9223372036854775807", ""] {
            assert!(vsync_ids(&raw.replace("15", bad)).is_err());
        }
        assert!(vsync_ids(&raw.repeat(2)).is_err());
    }

    #[test]
    fn start_once_only_on_fresh_work_screen() {
        let node = |attrs: &str, y: i32| {
            format!(
                r#"<node package="{PACKAGE}" enabled="true" bounds="[1,{y}][90,{}]" {attrs}/>"#,
                y + 10
            )
        };
        let work = node(r#"resource-id="game_timer_mode_work" checked="true""#, 20);
        let clock = node(r#"text="00:00:00""#, 40);
        let start = node(r#"resource-id="focus_timer_start""#, 60);
        let slot = node(r#"content-desc="任务 01 时钟""#, 90);
        let xml = format!("{work}{clock}{start}{slot}");
        assert_eq!(initial_control(&xml), Some([1, 60, 90, 70]));
        for bad in [
            xml.replace(START, PAUSE),
            xml.replace(START, RESUME),
            xml.replace("00:00:00", "00:00:01"),
            xml.replace("true\" bounds", "false\" bounds"),
            xml.replace("checked=\"true\"", "checked=\"false\""),
            xml.clone() + &start,
            xml.replace("任务 01", "任务 02"),
        ] {
            assert_eq!(initial_control(&bad), None);
        }
    }
}
