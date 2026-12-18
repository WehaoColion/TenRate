//! Unscored, same-run comparison. No ADB traffic during the gate.
//! Do not infer tap vs Back by parity: Android's ring may begin mid-transition.
const HALF_SETTLE: u64 = 450_000_000; // 900 ms between actions in android_knowledge_motion_replay
const LONG_QUEUE: u64 = 16_700_000;
const MARKER: &str = "---PROFILEDATA---";

#[derive(Default)]
struct Group {
    frames: Vec<u64>,
    handle_to_queue: Vec<u64>,
}

impl Group {
    fn report(mut self, name: &str) -> String {
        let p90 = |v: &mut [u64]| {
            v.sort_unstable();
            match v.len() {
                0 => "n/a".to_owned(),
                n => format!("{:.3}", v[(9 * n).div_ceil(10) - 1] as f64 / 1e6),
            }
        };
        let slow = self.frames.iter().filter(|&&d| d > 50_000_000).count();
        format!(
            "{name} rows={} raw_over_50ms={slow} raw_p90_ms={} handle_to_queue_p90_ms={}",
            self.frames.len(),
            p90(&mut self.frames),
            p90(&mut self.handle_to_queue)
        )
    }
}

pub fn report(raw: &str) -> String {
    let mut sections = raw.split(MARKER);
    // Never join neighboring windows, unterminated profiles or different clocks.
    let (Some(profile), Some(_), None) = (sections.nth(1), sections.next(), sections.next()) else {
        return "unscored: need one complete profile".into();
    };
    let mut lines = profile.trim().lines();
    let header: Vec<_> = lines
        .next()
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .collect();
    let names = [
        "Flags",
        "InputEventId",
        "IntendedVsync",
        "HandleInputStart",
        "SyncQueued",
        "SyncStart",
        "SwapBuffers",
        "SwapBuffersCompleted",
        "FrameCompleted",
    ];
    let mut offsets = [0; 9];
    for (index, key) in offsets.iter_mut().zip(names) {
        let mut matches = header.iter().enumerate().filter(|(_, col)| **col == key);
        let Some((i, _)) = matches.next() else {
            return format!("unscored: missing {key}");
        };
        if matches.next().is_some() {
            return format!("unscored: duplicate {key}");
        }
        *index = i;
    }
    let (mut input, mut tail) = (Group::default(), Group::default());
    let (mut excluded, mut long) = (0_usize, 0_usize);
    let (mut queued, mut overlap) = (0_u128, 0_u128);
    let mut previous: Option<(i64, i64, i64, i64)> = None;
    for line in lines.filter(|s| !s.trim().is_empty()) {
        let fields: Vec<_> = line.split(',').map(str::trim).collect();
        let parsed = offsets.map(|i| fields.get(i)?.parse::<i64>().ok());
        // A missing/flagged row breaks the chain. A negative Android event ID is valid.
        let prior = previous.take();
        excluded += 1;
        let [Some(0), Some(event), Some(v), Some(h), Some(q), Some(s), Some(a), Some(b), Some(f)] =
            parsed
        else {
            continue;
        };
        if i32::try_from(event).is_err()
            || !(0 < v && v <= h && h <= q && q <= s && s <= a && a <= b && b <= f && f < i64::MAX)
        {
            continue;
        }
        let (group, start) = if event != 0 {
            (&mut input, v)
        } else {
            let Some((start, prev_v, prev_a, prev_b)) = prior else {
                continue;
            };
            if v <= prev_v || v.abs_diff(start) >= HALF_SETTLE || prev_b > s {
                continue;
            }
            let wait = s.abs_diff(q);
            if wait > LONG_QUEUE {
                // Count only the actual intersection, not two overlapping durations added together.
                long += 1;
                queued += u128::from(wait);
                overlap += (prev_b.min(s) - prev_a.max(q)).max(0) as u128;
            }
            (&mut tail, start)
        };
        excluded -= 1;
        group.frames.push(f.abs_diff(v));
        group.handle_to_queue.push(q.abs_diff(h));
        previous = Some((start, v, a, b));
    }
    format!("Unscored retained rows only: excluded={excluded} (raw IntendedVsync to FrameCompleted; not Android percentiles)\n{}\n{}\nfollowing_queue_over_16.7ms={long} queued_ns={queued} overlap_previous_swap_ns={overlap}",
        input.report("input_marked"), tail.report("following_within_450ms"))
}

#[cfg(test)]
mod tests {
    use super::*;
    const HEAD: &str = "SyncQueued,Flags,InputEventId,IntendedVsync,HandleInputStart,SyncStart,SwapBuffers,SwapBuffersCompleted,FrameCompleted,";
    const FIRST: &str = "8000000,0,-123,1000000,2000000,9000000,12000000,33000000,34000000,";
    const TAIL: &str = "20000000,0,0,17000000,18000000,40000000,41000000,66000000,68000000,";
    fn dump(body: &str) -> String {
        format!("{MARKER}\n{HEAD}\n{body}\n{MARKER}")
    }

    #[test]
    fn negative_input_and_exact_swap_overlap_are_scoped_to_adjacent_rows() {
        let r = report(&dump(&format!("{FIRST}\n{TAIL}")));
        assert!(r.contains("input_marked rows=1 raw_over_50ms=0 raw_p90_ms=33.000"));
        assert!(r.contains("following_within_450ms rows=1 raw_over_50ms=1 raw_p90_ms=51.000"));
        assert!(r.contains("queued_ns=20000000 overlap_previous_swap_ns=13000000"));
        let disjoint = TAIL
            .replace("20000000,", "34000000,")
            .replace("40000000,41000000,", "52000000,53000000,");
        assert!(report(&dump(&format!("{FIRST}\n{disjoint}")))
            .contains("queued_ns=18000000 overlap_previous_swap_ns=0"));
    }

    #[test]
    fn no_join_across_ring_start_bad_rows_missing_inputs_or_pause() {
        for bad in [
            TAIL.replace(",0,0,", ",1,0,"),
            TAIL.replace("68000000", "9223372036854775807"),
            TAIL.replace("40000000", "19000000"),
            "broken".to_owned(),
        ] {
            let r = report(&dump(&format!("{TAIL}\n{FIRST}\n{bad}\n{TAIL}")));
            assert!(r.contains("excluded=3") && r.contains("following_within_450ms rows=0"));
        }
        let late = "470000000,0,0,451000000,460000000,490000000,491000000,492000000,493000000,";
        assert!(report(&dump(&format!("{FIRST}\n{late}"))).contains("excluded=1"));
    }

    #[test]
    fn ambiguous_input_is_never_best_effort_attribution() {
        assert!(report(&dump(FIRST).replace("Flags", "Slot")).contains("missing Flags"));
        assert!(report(&dump(FIRST).replace("Flags", "Flags,Flags")).contains("duplicate Flags"));
        assert!(
            report(&format!("{}{}", dump(FIRST), dump(TAIL))).contains("need one complete profile")
        );
        assert!(report(&dump(FIRST).trim_end_matches(MARKER)).contains("need one complete profile"));
    }
}
