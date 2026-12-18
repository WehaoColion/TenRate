//! Offline diagnostic only. Does not score, mutate, or resample the timer gate.
//! rustc --edition=2021 -D warnings tools/android_timer_overlap.rs -o timer-overlap
//! unzip -p EVIDENCE.zip timer_scroll_frames.txt | ./timer-overlap > rows.csv
//! One complete, single-window dumpsys gfxinfo framestats report on stdin.
//! CSV on stdout and nearest-rank summaries on stderr. Nonzero means no report.
//! Overlap is temporal, not proof of blocking, a host stall, or a GPU bottleneck.

use std::{collections::BTreeSet, io::Read, process::ExitCode};

const WINDOW: &str = "com.ofairyo.gridtimer/com.ofairyo.gridtimer.MainActivity";
const KEYS: [&str; 13] = [
    "Flags",
    "FrameTimelineVsyncId",
    "IntendedVsync",
    "HandleInputStart",
    "DrawStart",
    "SyncQueued",
    "SyncStart",
    "IssueDrawCommandsStart",
    "SwapBuffers",
    "SwapBuffersCompleted",
    "FrameCompleted",
    "CommandSubmissionCompleted",
    "GpuCompleted",
];

#[derive(Clone, Copy, Debug)]
struct Frame {
    id: u64,
    intended: u64,
    input: u64,
    draw: u64,
    queued: u64,
    sync: u64,
    issue: u64,
    swap: u64,
    swapped: u64,
    done: u64,
    submission: u64,
    gpu: u64,
}

fn parse(raw: &str) -> Result<(u32, Vec<Frame>), String> {
    let reports: Vec<_> = raw.split("---PROFILEDATA---").collect();
    let [before, data, after] = reports.as_slice() else {
        return Err("expected exactly one frame ring".into());
    };
    let fields = |key: &str| {
        raw.lines()
            .filter_map(|l| l.trim().strip_prefix(key))
            .collect::<Vec<_>>()
    };
    let owners = fields("** Graphics info for pid ");
    let [owner] = owners.as_slice() else {
        return Err("ambiguous process".into());
    };
    let pid = owner
        .strip_suffix(" [com.ofairyo.gridtimer] **")
        .and_then(|p| p.parse::<u32>().ok())
        .filter(|&p| p > 0)
        .ok_or("unexpected process")?;
    if fields("Window: ") != [WINDOW] || !before.contains(WINDOW) || after.contains("Window: ") {
        return Err("unexpected or ambiguous timer window".into());
    }
    let mut lines = data.trim().lines();
    let header = lines.next().ok_or("empty frame ring")?;
    let columns: Vec<_> = header.split(',').map(str::trim).collect();
    let mut offsets = [0usize; KEYS.len()];
    for (pos, key) in offsets.iter_mut().zip(KEYS) {
        let mut found = columns.iter().enumerate().filter(|(_, k)| **k == key);
        *pos = found.next().ok_or_else(|| format!("missing {key}"))?.0;
        if found.next().is_some() {
            return Err(format!("duplicate {key}"));
        }
    }
    let n = lines.clone().count();
    let counts = fields("Total frames rendered: ");
    if n == 0 || counts.is_empty() || counts.iter().any(|c| c.parse::<usize>() != Ok(n)) {
        return Err(format!(
            "incomplete/empty ring: raw={n}, rendered={counts:?}"
        ));
    }
    let mut frames = Vec::<Frame>::with_capacity(n);
    let mut tokens = BTreeSet::new();
    for (i, line) in lines.enumerate() {
        let row: Vec<_> = line.split(',').map(str::trim).collect();
        if row.len() != columns.len() {
            return Err(format!("row {i}: column count"));
        }
        let mut values = [0u64; KEYS.len()];
        for ((v, offset), key) in values.iter_mut().zip(offsets).zip(KEYS) {
            *v = row[offset]
                .parse()
                .map_err(|_| format!("row {i}: invalid {key}"))?;
            if *v >= i64::MAX as u64 || (*v == 0) != (key == "Flags") {
                return Err(format!("row {i}: unsupported {key}={v}"));
            }
        }
        let [_, id, intended, input, draw, queued, sync, issue, swap, swapped, done, submission, gpu] =
            values;
        if !tokens.insert(id)
            || !values[2..11].is_sorted()
            || gpu > done
            || gpu < submission
            || submission < issue
            || done == intended
        {
            return Err(format!(
                "row {i}: ambiguous token or reversed frame timestamps"
            ));
        }
        // Reject rather than drop/clamp any row. These inequalities guarantee that
        // only the immediately preceding render interval can intersect this queue.
        if let Some(p) = frames.last() {
            if intended <= p.intended || queued < p.sync || sync < p.swapped {
                return Err(format!(
                    "row {i}: unordered or overlapping render lifetimes"
                ));
            }
        }
        frames.push(Frame {
            id,
            intended,
            input,
            draw,
            queued,
            sync,
            issue,
            swap,
            swapped,
            done,
            submission,
            gpu,
        });
    }
    Ok((pid, frames))
}

const NAMES: [&str; 14] = [
    "frame",
    "pre_input",
    "ui_including_draw",
    "draw_only",
    "queue",
    "queue_in_prev_render",
    "queue_in_prev_swap",
    "queue_outside_prev",
    "render_sync",
    "render_draw",
    "swap",
    "post_swap",
    "submission_to_gpu_end",
    "swap_and_submission_intersection",
];

// Half-open [start, end) intervals. Touching or disjoint endpoints have zero overlap.
fn overlap(a: u64, b: u64, c: u64, d: u64) -> u64 {
    let lo = a.max(c);
    let hi = b.min(d);
    if lo < hi {
        hi - lo
    } else {
        0
    }
}

fn measure(f: Frame, previous: Option<Frame>) -> Result<[u64; NAMES.len()], String> {
    let q = f.sync - f.queued;
    let (r, s) = previous.map_or((0, 0), |p| {
        (
            overlap(f.queued, f.sync, p.sync, p.swap),
            overlap(f.queued, f.sync, p.swap, p.swapped),
        )
    });
    // The first row includes no evidence about any pre-reset renderer work;
    // its full queue is retained (outside the observed previous interval).
    let rest = q
        .checked_sub(r)
        .and_then(|n| n.checked_sub(s))
        .ok_or("queue partition")?;
    // Never add a submission-to-GPU latency to swap or assume an identical start.
    let gpu_tail = f.gpu - f.submission;
    let shared = overlap(f.swap, f.swapped, f.submission, f.gpu);
    Ok([
        f.done - f.intended,
        f.input - f.intended,
        f.queued - f.input,
        f.queued - f.draw,
        q,
        r,
        s,
        rest,
        f.issue - f.sync,
        f.swap - f.issue,
        f.swapped - f.swap,
        f.done - f.swapped,
        gpu_tail,
        shared,
    ])
}

fn analyze(raw: &str) -> Result<(), String> {
    let (pid, frames) = parse(raw)?;
    let rows = frames
        .iter()
        .enumerate()
        .map(|(i, &f)| measure(f, i.checked_sub(1).map(|j| frames[j])))
        .collect::<Result<Vec<_>, _>>()?;
    println!("vsync_id,{}_ns", NAMES.join("_ns,"));
    for (f, row) in frames.iter().zip(&rows) {
        println!(
            "{},{}",
            f.id,
            row.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
        );
    }
    eprintln!(
        "unscored pid={pid} frames={} dropped=0 clamped=0 no_observed_predecessor=1",
        rows.len()
    );
    eprintln!("interval,total_ns,min_ns,p50_ns,p95_ns,max_ns,over_16700000ns");
    for (column, label) in NAMES.iter().enumerate() {
        let mut v = rows.iter().map(|r| r[column]).collect::<Vec<_>>();
        v.sort_unstable();
        let rank = |pct: usize| v[(v.len() * pct).div_ceil(100) - 1];
        let sum = v.iter().map(|&t| u128::from(t)).sum::<u128>();
        let over = v.iter().filter(|&&x| x > 16_700_000).count();
        eprintln!(
            "{label},{sum},{},{},{},{},{over}",
            v[0],
            rank(50),
            rank(95),
            rank(100)
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut raw = String::new();
    match std::io::stdin()
        .read_to_string(&mut raw)
        .map_err(|e| e.to_string())
        .and_then(|_| analyze(&raw))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("unavailable: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> String {
        format!("** Graphics info for pid 55 [com.ofairyo.gridtimer] **\nTotal frames rendered: 2\nWindow: {WINDOW}\nTotal frames rendered: 2\n---PROFILEDATA---\n{},\n0,12,10,11,12,15,17,18,23,35,37,23,37,\n0,13,15,16,17,20,39,42,47,52,52,47,50,\n---PROFILEDATA---\n", KEYS.join(","))
    }

    #[test]
    fn disjoint_queue_and_intersecting_swap_gpu() {
        let (pid, frames) = parse(&sample()).unwrap();
        assert_eq!(pid, 55);
        assert_eq!(measure(frames[0], None).unwrap()[4..8], [2, 0, 0, 2]);
        let row = measure(frames[1], Some(frames[0])).unwrap();
        assert_eq!(row, [37, 1, 4, 3, 19, 3, 12, 4, 3, 5, 5, 0, 3, 3]);
        assert_eq!(
            row[0],
            row[1] + row[2] + row[4] + row[8] + row[9] + row[10] + row[11]
        );
        assert_eq!(row[4], row[5] + row[6] + row[7]);
    }

    #[test]
    fn half_open_overlap_matches_enumerated_points() {
        for a in 0..10 {
            for b in a..10 {
                for c in 0..10 {
                    for d in c..10 {
                        assert_eq!(
                            overlap(a, b, c, d),
                            (a..b).filter(|x| (c..d).contains(x)).count() as u64
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn no_partial_ring_wrong_owner_or_counter_disagreement() {
        let raw = sample();
        assert!(parse(&raw.repeat(2)).is_err());
        for (from, to) in [
            ("rendered: 2", "rendered: 3"),
            ("MainActivity", "AnotherActivity"),
            ("pid 55", "pid 0"),
            ("pid 55 [com.", "pid 55 [org."),
            ("Flags,", "Flags,Flags,"),
            ("SyncStart,", "NoStart,"),
            ("0,13,15", "1,13,15"),
            ("0,13,15", "0,12,15"),
            ("0,13,15", "0,13,10"),
            ("0,13,15", "0,13,0"),
            ("0,13,15", "0,13,9223372036854775807"),
            ("52,47,50,", "52,"),
        ] {
            assert!(parse(&raw.replacen(from, to, 1)).is_err(), "{from} -> {to}");
        }
    }

    #[test]
    fn do_not_assume_swap_and_submission_start_together() {
        for (start, tail, shared) in [(43, 7, 3), (49, 1, 1), (50, 0, 0)] {
            let (_, frames) =
                parse(&sample().replace("52,47,50,", &format!("52,{start},50,"))).unwrap();
            let row = measure(frames[1], Some(frames[0])).unwrap();
            assert_eq!(row[12..], [tail, shared]);
        }
        for bad in [41, 51] {
            assert!(parse(&sample().replace("52,47,50,", &format!("52,{bad},50,"))).is_err());
        }
    }

    #[test]
    fn no_reverse_or_ambiguous_intervals() {
        for bad in ["16,16,16,39", "16,17,20,34", "16,17,40,39", "16,12,20,39"] {
            assert!(
                parse(&sample().replace("16,17,20,39", bad)).is_err(),
                "{bad}"
            );
        }
        assert!(parse(&sample().replace("52,47,50,", "52,47,53,")).is_err());
    }
}
