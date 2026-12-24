//! Durations in the Android framestats ring. Keep aggregate gfxinfo counters
//! separate because they can cover more frames than the retained timestamps.
const STAGES: [(&str, &str, &str); 7] = [
    ("frame", "IntendedVsync", "FrameCompleted"),
    ("ui_draw", "DrawStart", "SyncQueued"),
    ("render_queue", "SyncQueued", "SyncStart"),
    ("render_sync", "SyncStart", "IssueDrawCommandsStart"),
    ("render_draw", "IssueDrawCommandsStart", "SwapBuffers"),
    ("swap", "SwapBuffers", "SwapBuffersCompleted"),
    (
        "submit_to_gpu_complete",
        "CommandSubmissionCompleted",
        "GpuCompleted",
    ),
];

#[derive(Default)]
pub struct Samples {
    rows: usize,
    flagged: usize,
    stages: [Vec<u64>; STAGES.len()],
}

impl Samples {
    pub fn parse(frames: &str) -> Self {
        let mut result = Self::default();
        for profile in frames.split("---PROFILEDATA---").skip(1).step_by(2) {
            let mut lines = profile.trim().lines();
            let Some(header) = lines.next() else { continue };
            let columns: Vec<_> = header.split(',').map(str::trim).collect();
            let index = |key: &str| columns.iter().position(|item| *item == key);
            let offsets = STAGES.map(|(_, a, b)| index(a).zip(index(b)));
            let flags = index("Flags");
            for line in lines.filter(|s| !s.trim().is_empty()) {
                result.rows += 1;
                let fields: Vec<_> = line.split(',').map(str::trim).collect();
                let flagged = flags.and_then(|i| fields.get(i)).copied() != Some("0");
                result.flagged += usize::from(flagged);
                let stamp = |i: usize| {
                    fields
                        .get(i)?
                        .parse::<u64>()
                        .ok()
                        .filter(|n| *n > 0 && *n < i64::MAX as u64)
                };
                for (i, slot) in offsets.iter().enumerate() {
                    // Keep the complete frame distribution, even for flagged
                    // frames. Stage comparisons retain Android's normal rows.
                    if flagged && i != 0 {
                        continue;
                    }
                    let Some((a, b)) = *slot else { continue };
                    if let Some(delta) = stamp(a).zip(stamp(b)).and_then(|(a, b)| b.checked_sub(a))
                    {
                        result.stages[i].push(delta);
                    }
                }
            }
        }
        for stage in &mut result.stages {
            stage.sort_unstable();
        }
        result
    }

    pub fn report(&self) -> String {
        let mut lines = vec![format!(
            "retained_rows={} flagged={} missing_frame_duration={} (frame includes flagged, stages unflagged)",
            self.rows, self.flagged, self.rows - self.stages[0].len()
        )];
        for ((label, _, _), values) in STAGES.iter().zip(&self.stages) {
            if values.is_empty() {
                continue;
            }
            let us = |q| nearest_rank(values, q) as f64 / 1000.0;
            lines.push(format!(
                "{label} samples={} p50_us={:.3} p90_us={:.3} p95_us={:.3} p99_us={:.3} max_us={:.3}",
                values.len(), us(50), us(90), us(95), us(99), us(100)
            ));
        }
        lines.join("\n")
    }

    pub fn whole_scroll_budget(&self, rendered: u32) -> Result<(), String> {
        // The aggregate can outlive the timestamp ring. A surviving suffix cannot clear this gate.
        if self.rows as u64 != u64::from(rendered) {
            return Err(format!("Incomplete scroll capture: gfxinfo rendered {rendered} frames, framestats retained {}; whole-window P95 not verified", self.rows));
        }
        self.scroll_budget()
    }

    pub fn scroll_budget(&self) -> Result<(), String> {
        let samples = &self.stages[0];
        if samples.is_empty() || self.rows != samples.len() {
            return Err("Incomplete scroll frame timestamps; cannot verify the budget".into());
        }
        let p95 = nearest_rank(samples, 95);
        if p95 > 16_700_000 {
            return Err(format!(
                "Scroll P95 {p95}ns exceeds the 60Hz target of 16700000ns"
            ));
        }
        Ok(())
    }
}

fn nearest_rank(sorted: &[u64], percentile: usize) -> u64 {
    sorted[(sorted.len() * percentile).div_ceil(100) - 1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_scroll_requires_complete_coverage() {
        let one = Samples::parse("---PROFILEDATA---\nFlags,IntendedVsync,FrameCompleted,\n0,1,2,\n---PROFILEDATA---");
        assert!(one.whole_scroll_budget(1).is_ok());
        assert!(one.whole_scroll_budget(200).unwrap_err().contains("whole-window P95 not verified"));
        assert!(one.whole_scroll_budget(0).is_err());
        assert!(Samples::default().whole_scroll_budget(0).is_err());
    }

    #[test]
    fn incomplete_and_flagged_frames_cannot_silently_pass_the_budget() {
        let mut raw = "---PROFILEDATA---\nSyncQueued,Flags,DrawStart,SyncStart,IntendedVsync,FrameCompleted,\n".to_owned();
        for _ in 0..19 {
            raw.push_str("9000,0,2000,11000,1000,16701000,\n");
        }
        raw.push_str("4000,1,6000,9223372036854775807,1000,61001000,\n");
        let boundary = Samples::parse(&raw);
        assert_eq!(boundary.stages[1], vec![7000; 19]);
        assert_eq!(boundary.stages[2], vec![2000; 19]);
        assert!(boundary.scroll_budget().is_ok());
        raw.push_str("4000,1,6000,10000,1000,16701001,\n");
        let slow = Samples::parse(&raw);
        assert_eq!(nearest_rank(&slow.stages[0], 95), 16_700_001);
        assert!(slow.scroll_budget().is_err());
        let missing = Samples::parse("---PROFILEDATA---\nFlags,IntendedVsync,FrameCompleted,\n0,2,3,\n0,2,9223372036854775807,\n---PROFILEDATA---");
        assert!(missing.scroll_budget().is_err());
    }
}
