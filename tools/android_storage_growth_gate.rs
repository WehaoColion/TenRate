//! Preserve an independent ordered copy of the *previous* current row at each
//! confirmed edit. The app rotates that row into history on the next save.
use super::{cmd, require_stopped_app, DATABASE, STORAGE_ROUNDS};
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

const READER: &str = "/data/local/tmp/tenrate_history_readback";
const VERIFIED: &str = "verified_history_rows=3003 current=exact quarantine=0 quick_check=ok";

pub(super) struct Original {
    // Emulator-only fixture, kept in RAM. Never print or upload this reference.
    history: String,
    current: String,
    last_id: u64,
}

fn fields(record: &str) -> Result<(&str, u64, &str), String> {
    let (header, raw) = record.rsplit_once('|').ok_or("Incomplete growth record")?;
    let mut fields = header.split('|');
    let id = fields
        .next()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&id| id > 0)
        .ok_or("Missing history identity")?;
    let hash = |v: &str| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit());
    if !fields.next().is_some_and(hash)
        || !fields.next().is_some_and(hash)
        || fields.next().is_some()
        || raw.is_empty()
        || raw.len() % 2 != 0
        || !raw.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("Malformed snapshot evidence".into());
    }
    Ok((header, id, raw))
}

impl Original {
    pub(super) fn capture(initial: &str) -> Result<Self, String> {
        let seed = cmd(&["shell", "-T", READER, "--growth-initial", DATABASE])?;
        Self::new(seed, initial)
    }

    fn new(history: String, initial: &str) -> Result<Self, String> {
        let (header, last_id, raw) = fields(initial)?;
        if history.lines().count() != 3
            || !history.ends_with('\n')
            || history
                .lines()
                .last()
                .and_then(|line| line.rsplit_once('|'))
                .map(|r| r.0)
                != Some(header)
        {
            return Err("Could not pin the three original history rows".into());
        }
        Ok(Self {
            history,
            current: raw.to_owned(),
            last_id,
        })
    }

    pub(super) fn rotate(&mut self, receipt: &str) -> Result<(), String> {
        let (header, id, raw) = fields(receipt)?;
        if id <= self.last_id || raw == self.current {
            return Err("Current snapshot did not rotate to a new history row".into());
        }
        self.history.push_str(header);
        self.history.push('|');
        self.history.push_str(&self.current);
        self.history.push('\n');
        self.current.clear();
        self.current.push_str(raw);
        self.last_id = id;
        Ok(())
    }

    pub(super) fn verify(&self, root: &Path, phase: &str) -> Result<(), String> {
        require_stopped_app()?;
        // -T keeps the oracle byte-transparent. Bound the entire transfer,
        // not the original eight-second UI/SQLite edit deadline.
        let mut child = Command::new("timeout")
            .args([
                "180s",
                "adb",
                "shell",
                "-T",
                READER,
                "--verify-growth",
                DATABASE,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut pipe = child.stdin.take().ok_or("Missing growth comparison pipe")?;
        let sent = pipe
            .write_all(self.history.as_bytes())
            .and_then(|()| writeln!(pipe, "{}", self.current));
        drop(pipe);
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        require_stopped_app()?;
        if !out.status.success()
            || sent.is_err()
            || String::from_utf8_lossy(&out.stdout).trim() != VERIFIED
        {
            return Err(format!(
                "Growth {phase} readback unverified ({}): {}",
                out.status,
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        println!("{phase}: {VERIFIED}");
        fs::write(
            root.join(format!("verified_growth_{phase}.txt")),
            format!("{VERIFIED}\n"),
        )
        .map_err(|e| e.to_string())
    }
}

// Match precisely one inclusive du -k line. Includes WAL, SHM, spare pages
// and sidecars. Do not add parent/child rows or trust logical JSON lengths.
fn allocated_kib(sample: &str) -> Result<u64, String> {
    let database_dir = DATABASE
        .rsplit_once('/')
        .ok_or("Unexpected database path")?
        .0;
    let mut sizes = sample.lines().filter_map(|line| {
        let mut cols = line.split_whitespace();
        let value = cols.next()?;
        (cols.next()? == database_dir && cols.next().is_none()).then_some(value)
    });
    let kib = sizes
        .next()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&v| v > 0)
        .ok_or("Missing positive database allocation")?;
    if sizes.next().is_some() {
        return Err("Ambiguous database allocation".into());
    }
    Ok(kib)
}

fn budget(api: &str, initial: u64, restarted: u64) -> Result<(bool, String), String> {
    // .107, 5038db7c, run 49729678119 jobs 153201626443 / 153201626445:
    // identical signed-app layout, 16-byte note, rounds 0 and 3000+restart.
    // Require at least half off both total and incremental allocated KiB;
    // inflating the starting footprint must not create a passing result.
    let baseline: u64 = match api {
        "35" => 12484,
        "36" => 12480,
        _ => return Err("Unknown API for growth baseline".into()),
    };
    let limit = baseline / 2;
    let growth_limit = (baseline - 348) / 2;
    let growth = restarted.saturating_sub(initial);
    let pass = restarted <= limit && growth <= growth_limit;
    let status = if pass { "PASS" } else { "FAIL" };
    Ok((pass,format!("size_gate={status} api={api} edits={STORAGE_ROUNDS} initial_kib={initial} restarted_kib={restarted} max_kib={limit} growth_kib={growth} max_growth_kib={growth_limit} baseline_initial_kib=348 baseline_restarted_kib={baseline}")))
}

pub(super) fn finish(root: &Path) -> Result<String, String> {
    let sample = |stage: &str| {
        fs::read_to_string(root.join(format!("storage_{stage}.txt"))).map_err(|e| e.to_string())
    };
    let api = cmd(&["shell", "getprop", "ro.build.version.sdk"])?;
    let (pass, result) = budget(
        api.trim(),
        allocated_kib(&sample("0000")?)?,
        allocated_kib(&sample("restarted")?)?,
    )?;
    println!("durability=PASS {result}");
    fs::write(
        root.join("growth_gate.txt"),
        format!("durability=PASS {VERIFIED}\n{result}\n"),
    )
    .map_err(|e| e.to_string())?;
    if !pass {
        return Err(format!("Durability PASS: {VERIFIED} before and after restart. Physical size budget failed: {result}"));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_compares_prior_current_not_the_new_body() {
        let row = |id, raw: &str| format!("{id}|{}|{}|{raw}", "a".repeat(64), "b".repeat(64));
        let seed = format!("{}\n{}\n{}\n", row(1, "AB"), row(2, "CD"), row(3, "EF"));
        assert!(Original::new(seed.clone(), &row(2, "11")).is_err());
        let mut data = Original::new(seed.clone(), &row(3, "11")).unwrap();
        assert!(data.rotate(&row(3, "22")).is_err());
        assert!(data.rotate(&row(4, "11")).is_err());
        assert!(data.rotate(&row(4, "22\nBAD")).is_err());
        data.rotate(&row(4, "22")).unwrap();
        data.rotate(&row(5, "11")).unwrap();
        assert_eq!(
            data.history,
            format!("{seed}{}\n{}\n", row(4, "11"), row(5, "22"))
        );
        assert_eq!(data.current, "11");
    }

    #[test]
    fn both_real_regressions_fail_and_boundary_is_inclusive() {
        assert_eq!(STORAGE_ROUNDS, 3000);
        for (api, old) in [("35", 12484), ("36", 12480)] {
            assert!(!budget(api, 348, old).unwrap().0);
            assert!(budget(api, 348, old / 2).unwrap().0);
            assert!(!budget(api, 5000, old / 2 + 1).unwrap().0);
            assert!(budget(api, 174, old / 2).unwrap().0);
            assert!(!budget(api, 173, old / 2).unwrap().0);
        }
        assert!(budget("34", 348, 128).is_err());
    }

    #[test]
    fn du_requires_a_single_database_directory_total() {
        let dir = DATABASE.rsplit_once('/').unwrap().0;
        let sample =
            format!("4139\t{dir}\n3000\t{dir}/child\n5300\t/data/user/0/com.ofairyo.gridtimer");
        assert_eq!(allocated_kib(&sample).unwrap(), 4139);
        assert!(allocated_kib(&format!("{sample}\n{sample}")).is_err());
        assert!(allocated_kib(&format!("0\t{dir}")).is_err());
        assert!(allocated_kib("history_bytes|40").is_err());
    }
}
