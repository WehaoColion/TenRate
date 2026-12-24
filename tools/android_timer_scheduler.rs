//! Extra, unscored scheduler evidence for the existing emulator-only Perfetto
//! crossover. Time on a guest vCPU is not host CPU work. Waking-to-run includes
//! wakeup latency; blocked time doesn't identify the fence, lock or call.
//! Stages across frames can overlap. Never total these to infer presentation.
use crate::android_owner_buffer_proof::{fields, Field::*};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Edge {
    In(u64),       // CPU
    Out(u64, u64), // CPU, Linux prev_state
    Waking,
}

type Events = Vec<(u64, Edge)>;

#[derive(Default)]
struct Trace {
    events: BTreeMap<u64, Events>,
    app_threads: BTreeSet<u64>,
    render_threads: BTreeSet<u64>,
    offsets: Vec<i64>,
    draws: BTreeMap<u64, BTreeSet<u64>>,
    submits: BTreeMap<u64, BTreeSet<u64>>,
    other_owners: BTreeSet<u64>,
}

fn number(b: &[u8], key: u64) -> Result<u64, String> {
    let mut value = None;
    fields(b, |id, field| {
        if id == key {
            let Number(n) = field else {
                return Err("Malformed scheduler field".into());
            };
            if value.replace(n).is_some() {
                return Err("Duplicate scheduler field".into());
            }
        }
        Ok(())
    })?;
    value.ok_or_else(|| format!("Missing scheduler field {key}"))
}

// A thread name is not an identity: on API 36 a release-fence helper can share
// the app's RenderThread comm. Only exact app-owned HWUI frame markers count.
#[derive(Debug, PartialEq, Eq)]
enum Hwui { Draw, Submit }

fn unsigned(text: &str) -> Option<u64> {
    (!text.is_empty() && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok()).flatten()
}

fn hwui_marker(raw: &[u8], pid: u64) -> Option<(Hwui, u64)> {
    let line = std::str::from_utf8(raw).ok()?;
    let (owner, label) = line.strip_suffix('\n')?.strip_prefix("B|")?.split_once('|')?;
    if unsigned(owner)? != pid { return None; }
    if let Some(token) = label.strip_prefix("DrawFrames ") {
        return Some((Hwui::Draw, unsigned(token)?));
    }
    // Require a real MainActivity window submission, not a callback/counter
    // mentioning a vsync ID or another layer in the same process.
    let (window, rest) = label.strip_prefix("setFrameTimelineInfo(VRI[MainActivity]#")?
        .split_once(") frameNumber: ")?;
    let (frame, token) = rest.split_once(" vsyncId: ")?;
    unsigned(window)?;
    unsigned(frame)?;
    Some((Hwui::Submit, unsigned(token)?))
}

// perfetto/protos/perfetto/trace/{clock_snapshot,ps/process_tree,
// ftrace/{ftrace_event_bundle,ftrace_event,sched}}.proto, v48.1.
impl Trace {
    fn clock(&mut self, clocks: &[u8]) -> Result<(), String> {
        let (mut mono, mut boot) = (None, None);
        fields(clocks, |id, field| {
            if let (1, Bytes(clock)) = (id, field) {
                let slot = match number(clock, 1)? {
                    3 => &mut mono,
                    6 => &mut boot,
                    _ => return Ok(()),
                };
                // Android system snapshots record absolute nanoseconds.
                fields(clock, |id, f| match (id, f) {
                    (3, Number(0)) | (4, Number(1)) => Ok(()),
                    (3 | 4, _) => Err("Unsupported clock encoding".into()),
                    _ => Ok(()),
                })?;
                let stamp = i64::try_from(number(clock, 2)?).map_err(|_| "Clock out of range")?;
                if slot.replace(stamp).is_some() {
                    return Err("Ambiguous system clock".into());
                }
            }
            Ok(())
        })?;
        if let (Some(m), Some(b)) = (mono, boot) {
            self.offsets.push(b - m);
        }
        Ok(())
    }

    fn render_tid(&self, pid: u64, matched: &BTreeSet<u64>) -> Result<u64, String> {
        let ids: Vec<_> = self.app_threads.intersection(&self.render_threads).copied().collect();
        let tid = match ids.as_slice() {
            [one] => *one,
            // In the ambiguous case every independently matched SurfaceFrame
            // must have BOTH the matching draw and window submission on exactly
            // one same TID. Never choose by name, CPU time or number of samples.
            [_, _, ..] if !matched.is_empty() && self.draws.len() == 1 && self.submits.len() == 1 => {
                let (&draw_tid, draws) = self.draws.first_key_value().unwrap();
                let (&submit_tid, submits) = self.submits.first_key_value().unwrap();
                if draw_tid != submit_tid || !ids.contains(&draw_tid) || draws != matched || submits != matched {
                    return Err("Ambiguous timer RenderThread frame ownership".into());
                }
                draw_tid
            }
            _ => return Err("Expected a unique app RenderThread or complete per-frame ownership".into()),
        };
        if tid == pid || pid == 0 || tid == 0 || self.other_owners.contains(&tid)
            || self.draws.keys().chain(self.submits.keys()).any(|candidate| *candidate != tid)
        {
            return Err("Conflicting timer RenderThread identity".into());
        }
        Ok(tid)
    }

    fn bundle(&mut self, b: &[u8], pid: u64, matched: &BTreeSet<u64>) -> Result<(), String> {
        let cpu = number(b, 1)?;
        fields(b, |id, field| match (id, field) {
            (3, Number(0)) | (5, Number(0)) => Ok(()),
            (3, _) => Err("Ftrace events lost".into()),
            (4, _) => Err("Compact scheduler encoding unsupported".into()),
            (5, _) => Err("Expected ftrace boot clock".into()),
            (2, Bytes(event)) => fields(event, |tag, field| {
                match (tag, field) {
                    (3, Bytes(print)) => fields(print, |key, field| {
                        if let (2, Bytes(buf)) = (key, field) {
                            if let Some((kind, token)) = hwui_marker(buf, pid) {
                                if matched.contains(&token) {
                                    let tid = number(event, 2)?;
                                    match kind {
                                        Hwui::Draw => self.draws.entry(tid).or_default().insert(token),
                                        Hwui::Submit => self.submits.entry(tid).or_default().insert(token),
                                    };
                                }
                            }
                        }
                        Ok(())
                    })?,
                    (4, Bytes(s)) => {
                        let t = number(event, 1)?;
                        let (prev, next, state) = (number(s, 2)?, number(s, 6)?, number(s, 4)?);
                        fields(s, |id, val| {
                            match (id, val) {
                                (1, Bytes(b"RenderThread")) => {
                                    self.render_threads.insert(prev);
                                }
                                (5, Bytes(b"RenderThread")) => {
                                    self.render_threads.insert(next);
                                }
                                _ => {}
                            }
                            Ok(())
                        })?;
                        self.events
                            .entry(prev)
                            .or_default()
                            .push((t, Edge::Out(cpu, state)));
                        self.events
                            .entry(next)
                            .or_default()
                            .push((t, Edge::In(cpu)));
                    }
                    (20, Bytes(w)) => self
                        .events
                        .entry(number(w, 2)?)
                        .or_default()
                        .push((number(event, 1)?, Edge::Waking)),
                    (487, _) => return Err("Scheduler counters encoding unsupported".into()),
                    _ => {}
                }
                Ok(())
            }),
            _ => Ok(()),
        })
    }

    fn parse(raw: &[u8], pid: u64, matched: &BTreeSet<u64>) -> Result<(Events, Events, i64, u64), String> {
        let mut tr = Self::default();
        fields(raw, |k, frame| {
            let (1, Bytes(packet)) = (k, frame) else {
                return Err("Malformed trace".into());
            };
            fields(packet, |id, value| match (id, value) {
                (1, Bytes(b)) => tr.bundle(b, pid, matched),
                (2, Bytes(tree)) => fields(tree, |k, f| {
                    if let (2, Bytes(thread)) = (k, f) {
                        let tid = number(thread, 1)?;
                        if number(thread, 3)? == pid {
                            tr.app_threads.insert(tid);
                        } else {
                            tr.other_owners.insert(tid);
                        }
                    }
                    Ok(())
                }),
                (6, Bytes(b)) => tr.clock(b),
                _ => Ok(()),
            })
        })?;
        let render = tr.render_tid(pid, matched)?;
        tr.offsets.sort_unstable();
        let shifts = &tr.offsets;
        // Only join CLOCK_MONOTONIC gfxinfo to BOOTTIME in continuous windows.
        if shifts.len() < 2 || shifts[0].abs_diff(*shifts.last().unwrap()) > 100_000 {
            return Err("Missing or unstable clock alignment".into());
        }
        let mut take = |tid| {
            let mut v = tr
                .events
                .remove(&tid)
                .ok_or("Missing application scheduler events")?;
            v.sort_by_key(|e| e.0);
            Ok::<_, String>(v)
        };
        Ok((take(pid)?, take(render)?, shifts[shifts.len() / 2], render))
    }
}

// Only assign an interval when **both** edges support it. Linux >=4.14
// sched_switch 0x100 reports preemption, not sleep (Perfetto task_state.cc).
fn split(events: &[(u64, Edge)], a: u64, b: u64) -> [u64; 4] {
    let mut ns = [0, 0, 0, b - a]; // guest running, ready/waking, blocked, unknown
    let start = events.partition_point(|e| e.0 < a).saturating_sub(1);
    for pair in events[start..].windows(2) {
        let ((s, x), (t, y)) = (pair[0], pair[1]);
        if s >= b {
            break;
        }
        let bucket = match (x, y) {
            (Edge::In(cpu), Edge::Out(other, _)) if cpu == other => 0,
            (Edge::Out(_, 0 | 0x100) | Edge::Waking, Edge::In(_)) => 1,
            (Edge::Out(_, 1 | 2), Edge::Waking) => 2,
            _ => continue,
        };
        let duration = b.min(t).saturating_sub(a.max(s));
        ns[bucket] += duration;
        ns[3] -= duration;
    }
    ns
}

pub(super) fn report(
    bytes: &[u8],
    pid: u64,
    frames: &str,
    matched: &BTreeSet<u64>,
) -> Result<String, String> {
    let (main, rt, shift, tid) = Trace::parse(bytes, pid, matched)?;
    let owner = format!("** Graphics info for pid {pid} [com.ofairyo.gridtimer] **");
    if !frames.lines().any(|l| l.trim() == owner) {
        return Err("Wrong timer frame owner".into());
    }
    let mut lines = frames
        .split("---PROFILEDATA---")
        .nth(1)
        .ok_or("No frame ring")?
        .trim()
        .lines();
    let names: Vec<_> = lines
        .next()
        .ok_or("No header")?
        .split(',')
        .map(str::trim)
        .collect();
    let columns = [
        "Flags",
        "FrameTimelineVsyncId",
        "IntendedVsync",
        "HandleInputStart",
        "SyncQueued",
        "SyncStart",
        "SwapBuffers",
        "SwapBuffersCompleted",
        "FrameCompleted",
    ];
    let idx = columns.map(|key| {
        let mut matches = names.iter().enumerate().filter(|(_, name)| **name == key);
        let first = matches.next()?.0;
        matches.next().is_none().then_some(first)
    });
    let mut csv = String::from(concat!(
        "vsync_id,matched_surface,flags,stage,tid,monotonic_to_boot_ns,wall_ns,",
        "guest_running_ns,ready_or_waking_ns,blocked_ns,unknown_ns\n"
    ));
    for row in lines {
        let cols: Vec<_> = row.split(',').map(str::trim).collect();
        let mut values = [0; 9];
        for (dest, col) in values.iter_mut().zip(idx) {
            *dest = col
                .and_then(|i| cols.get(i))
                .and_then(|s| s.parse().ok())
                .ok_or("Incomplete frame timestamps")?;
        }
        let [flags, id, ..] = values;
        let prefix = format!("{id},{},{flags}", matched.contains(&id));
        let stamps = &values[2..];
        if !matched.contains(&id)
            || flags != 0
            || !stamps.is_sorted()
            || stamps[0] == 0
            || stamps[6] >= i64::MAX as u64
        {
            csv.push_str(&format!("{prefix},unusable,,,,,,,\n"));
            continue;
        }
        let boot = |t: u64| t.checked_add_signed(shift).ok_or("Clock overflow");
        for (i, label) in ["pre_input", "ui", "queue", "render", "swap"]
            .iter()
            .enumerate()
        {
            let (events, thread) = if i < 2 { (&main, pid) } else { (&rt, tid) };
            let (a, b) = (boot(stamps[i])?, boot(stamps[i + 1])?);
            let [run, ready, blocked, unknown] = split(events, a, b);
            csv.push_str(&format!(
                "{prefix},{label},{thread},{shift},{},{run},{ready},{blocked},{unknown}\n",
                b - a
            ));
        }
    }
    Ok(csv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheduler_clips_edges_and_preserves_unknown_time() {
        let v = [
            (10, Edge::In(0)),
            (20, Edge::Out(0, 0x100)),
            (35, Edge::In(1)),
            (50, Edge::Out(1, 1)),
            (55, Edge::Waking),
            (59, Edge::In(1)),
            (63, Edge::Out(1, 2)),
        ];
        assert_eq!(split(&v, 0, 75), [29, 19, 5, 22]);
        assert_eq!(split(&v, 12, 58), [23, 18, 5, 0]);
        assert_eq!(split(&v, 35, 50), [15, 0, 0, 0]);
        assert_eq!(split(&v, 66, 80), [0, 0, 0, 14]);
        assert_eq!(
            split(&[(0, Edge::In(0)), (10, Edge::Out(1, 1))], 0, 10),
            [0, 0, 0, 10]
        );
    }

    #[test]
    fn frame_markers_require_an_exact_owned_main_window_marker() {
        assert_eq!(hwui_marker(b"B|2540|DrawFrames 23531\n", 2540), Some((Hwui::Draw, 23531)));
        assert_eq!(hwui_marker(b"B|2540|setFrameTimelineInfo(VRI[MainActivity]#0) frameNumber: 356 vsyncId: 23531\n", 2540), Some((Hwui::Submit, 23531)));
        for raw in [
            "I|2540|DrawFrames 23531\n", "B|2541|DrawFrames 23531\n", "B|2540|DrawFrames +23531\n",
            "B|2540|DrawFrames 23531 extra\n", "B|2540|DrawFrames 23531",
            "B|2540|setFrameTimelineInfo(VRI[Other]#0) frameNumber: 356 vsyncId: 23531\n",
            "B|2540|setFrameTimelineInfo(VRI[MainActivity]#x) frameNumber: 356 vsyncId: 23531\n",
            "B|2540|setFrameTimelineInfo(VRI[MainActivity]#0) frameNumber:  vsyncId: 23531\n",
        ] { assert!(hwui_marker(raw.as_bytes(), 2540).is_none(), "{raw}"); }
    }

    #[test]
    fn duplicate_renderthread_names_require_unique_measured_draws_and_submissions() {
        let tokens = BTreeSet::from([11, 12]);
        let fixture = || Trace {
            app_threads: BTreeSet::from([5, 7, 9]),
            render_threads: BTreeSet::from([7, 9, 20]),
            draws: BTreeMap::from([(7, tokens.clone())]),
            submits: BTreeMap::from([(7, tokens.clone())]),
            ..Trace::default()
        };
        assert_eq!(fixture().render_tid(5, &tokens).unwrap(), 7);
        for mode in 0..8 {
            let mut tr = fixture();
            match mode {
                0 => tr.draws.clear(),
                1 => tr.submits.clear(),
                2 => { tr.submits.get_mut(&7).unwrap().remove(&12); },
                3 => { tr.draws.insert(9, BTreeSet::from([12])); },
                4 => { tr.other_owners.insert(7); },
                5 => { tr.submits = BTreeMap::from([(9, tokens.clone())]); },
                6 => { tr.draws.insert(20, tokens.clone()); },
                _ => { tr.draws.get_mut(&7).unwrap().remove(&11); },
            }
            assert!(tr.render_tid(5, &tokens).is_err(), "{mode}");
        }
        assert!(fixture().render_tid(5, &BTreeSet::new()).is_err());
    }

    fn bytes(tag: u8, body: &[u8]) -> Vec<u8> {
        assert!(tag <= 15 && body.len() < 128);
        [vec![tag * 8 + 2, body.len() as u8], body.to_owned()].concat()
    }
    fn trace() -> Vec<u8> {
        // PID 5, app RenderThread 7. Two nonincremental snapshots, boot = mono + 1 ns.
        let clocks = bytes(1, &bytes(6, &[10, 4, 8, 3, 16, 10, 10, 4, 8, 6, 16, 11]));
        let tree = bytes(1, &bytes(2, &bytes(2, &[8, 7, 24, 5])));
        let switch = |time, prev, next| {
            let mut s = vec![16, prev, 32, 0, 48, next];
            if next == 7 {
                s.extend(bytes(5, b"RenderThread"));
            }
            let event = [vec![8, time], bytes(4, &s)].concat();
            bytes(1, &bytes(1, &[vec![8, 0], bytes(2, &event)].concat()))
        };
        [
            clocks.clone(),
            tree,
            switch(2, 1, 5),
            switch(15, 5, 7),
            switch(60, 7, 1),
            clocks,
        ]
        .concat()
    }
    const RING:&str="** Graphics info for pid 5 [com.ofairyo.gridtimer] **
---PROFILEDATA---
FrameTimelineVsyncId,Flags,IntendedVsync,HandleInputStart,SyncQueued,SyncStart,SwapBuffers,SwapBuffersCompleted,FrameCompleted,
99,0,4,7,14,20,30,45,46,
100,0,50,51,52,53,54,55,56,
101,0,57,58,59,60,61,62,45,
102,8,64,65,66,67,68,69,70,
---PROFILEDATA---";

    #[test]
    fn joins_the_app_render_thread_and_keeps_unmatched_stale_or_flagged_rows() {
        let ids = BTreeSet::from([99, 101, 102]);
        let raw = trace();
        let csv = report(&raw, 5, RING, &ids).unwrap();
        assert_eq!(csv.lines().count(), 9);
        assert!(csv.lines().all(|line| line.split(',').count() == 11));
        assert!(csv.contains("99,true,0,ui,5,1,7,7,0,0,0"));
        assert!(csv.contains("99,true,0,swap,7,1,15,15,0,0,0"));
        assert!(csv.contains("100,false,0,unusable"));
        assert!(csv.contains("101,true,0,unusable"));
        assert!(csv.contains("102,true,8,unusable"));
        assert!(report(&raw, 5, &RING.replace("pid 5", "pid 6"), &ids).is_err());
        assert!(report(
            &raw,
            5,
            &RING.replace("SyncQueued,", "SyncQueued,SyncQueued,"),
            &ids
        )
        .is_err());
    }

    #[test]
    fn missing_clock_wrong_process_lost_events_and_unsupported_encodings_are_not_evidence() {
        let raw = trace();
        assert!(Trace::parse(&raw, 6, &BTreeSet::new()).is_err());
        assert!(Trace::parse(&raw[16..], 5, &BTreeSet::new()).is_err());
        assert!(Trace::parse(&raw[..raw.len() - 1], 5, &BTreeSet::new()).is_err());
        for field in [vec![24, 1], vec![34, 0], vec![40, 1]] {
            let bad_bundle = bytes(1, &bytes(1, &[vec![8, 0], field].concat()));
            assert!(Trace::parse(&[raw.clone(), bad_bundle].concat(), 5, &BTreeSet::new()).is_err());
        }
        let step = bytes(
            1,
            &bytes(6, &[10, 4, 8, 3, 16, 10, 10, 6, 8, 6, 16, 0x80, 0x80, 8]),
        );
        assert!(Trace::parse(&[raw, step].concat(), 5, &BTreeSet::new()).is_err());
    }
}
