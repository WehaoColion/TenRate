//! Measures exact desktop journal writes in a fresh temporary database. Run in release mode.
use gridtimer_native::desktop_state_store::{
    DesktopSaveObserver, DesktopSavePhase, DesktopStateStore,
};
use std::{
    fmt::Write,
    fs,
    time::{Duration, Instant},
};

struct Measure {
    other: rusqlite::Connection,
    acquired: Option<Instant>,
    released: Option<Instant>,
    before_lock: bool,
    acquiring: Duration,
    phases: Vec<(DesktopSavePhase, Duration)>,
}
impl DesktopSaveObserver for Measure {
    fn measure<T>(&mut self, phase: DesktopSavePhase, operation: impl FnOnce() -> T) -> T {
        if matches!(phase, DesktopSavePhase::IncomingAnalysis) {
            self.before_lock = match self.other.execute_batch("BEGIN IMMEDIATE; ROLLBACK") {
                Ok(()) => true,
                Err(err) if err.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy) => {
                    false
                }
                Err(err) => panic!("cannot probe journal: {err}"),
            };
        }
        let start = Instant::now();
        let result = operation();
        let end = Instant::now();
        if matches!(
            phase,
            DesktopSavePhase::OpenAndFullIntegrity | DesktopSavePhase::WriterReservation
        ) && self.acquired.is_none()
        {
            match self.other.execute_batch("BEGIN IMMEDIATE; ROLLBACK") {
                Err(err) if err.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy) => {
                    self.acquired = Some(end);
                    self.acquiring = end - start;
                }
                Ok(()) => (),
                Err(err) => panic!("cannot probe journal: {err}"),
            }
        }
        if matches!(phase, DesktopSavePhase::SqliteCommit) {
            self.released = Some(end);
        }
        if let Some((_, elapsed)) = self.phases.iter_mut().find(|(key, _)| *key == phase) {
            *elapsed += end - start;
        } else {
            self.phases.push((phase, end - start));
        }
        result
    }
}
fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let count: usize = args[1].parse().unwrap();
    let samples: usize = args[2].parse().unwrap();
    assert!(samples > 0);
    let root = std::env::temp_dir().join(format!(
        "tenrate-lock-{}-{:032x}",
        std::process::id(),
        rand::random::<u128>()
    ));
    fs::create_dir(&root).unwrap();
    let path = root.join("journal.sqlite3");
    let store = DesktopStateStore::open(&path).unwrap();
    let mut base = String::from(r#"{"schemaVersion":15,"sessions":["#);
    for i in 0..count {
        if i != 0 {
            base.push(',');
        }
        write!(
            base,
            r#"{{"id":"s{i}","slotId":{},"endedAtEpochMillis":{},"durationMillis":10}}"#,
            i % 14 + 1,
            i + 10
        )
        .unwrap();
    }
    base.push_str(r#"],"notes":[{"id":"doc","content":"#);
    let fixture = |n: usize| {
        format!(
            "{base}\"内容 {n}\",\"updatedAtEpochMillis\":{}}}]}}",
            100 + n
        )
    };
    store
        .record_with_sync_state("owner", &fixture(0), b"test", 100, "local_save")
        .unwrap();
    let mut timer = Measure {
        other: rusqlite::Connection::open(&path).unwrap(),
        acquired: None,
        released: None,
        before_lock: false,
        acquiring: Duration::ZERO,
        phases: Vec::with_capacity(16),
    };
    timer.other.busy_timeout(Duration::ZERO).unwrap();
    let mut locks = Vec::new();
    let mut waits = Vec::new();
    let mut stages: Vec<(DesktopSavePhase, Vec<u128>)> = Vec::new();
    let mut totals = Vec::new();
    let mut open = 0;
    for i in 1..=samples {
        let raw = fixture(i);
        timer.acquired = None;
        timer.released = None;
        timer.phases.clear();
        let start = Instant::now();
        let (_, receipt) = DesktopStateStore::record_existing_save_session_observed(
            &path,
            "owner",
            &raw,
            100 + i as i64,
            "local_save",
            |p| Ok(p.unwrap().protected_sync_state.clone()),
            |_| Ok(()),
            |_| Ok(()),
            &mut timer,
        )
        .unwrap()
        .unwrap();
        totals.push(start.elapsed().as_micros());
        waits.push(timer.acquiring.as_micros());
        for &(phase, elapsed) in &timer.phases {
            if let Some((_, values)) = stages.iter_mut().find(|(key, _)| *key == phase) {
                values.push(elapsed.as_micros());
            } else {
                stages.push((phase, vec![elapsed.as_micros()]));
            }
        }
        locks.push((timer.released.unwrap() - timer.acquired.unwrap()).as_micros());
        assert_eq!(receipt.snapshot().app_data_json, raw);
        open += usize::from(timer.before_lock);
    }
    drop(timer);
    drop(store);
    let reopened = DesktopStateStore::open(&path)
        .unwrap()
        .latest_valid("owner", 1000)
        .unwrap()
        .unwrap();
    assert_eq!(reopened.app_data_json, fixture(samples));
    assert_eq!(reopened.protected_sync_state, b"test");
    println!(
        "rows={count} samples={samples} writer_available={open} db_bytes={}",
        fs::metadata(&path).unwrap().len()
    );
    let report = |name: &str, mut values: Vec<u128>| {
        assert_eq!(values.len(), samples);
        values.sort_unstable();
        let p = |q: usize| values[(samples * q).div_ceil(100) - 1];
        println!(
            "{name} p50={} p95={} p99={} max={}",
            p(50),
            p(95),
            p(99),
            p(100)
        );
    };
    for (name, values) in [
        ("lock_us", locks),
        ("save_us", totals),
        ("reserve_writer_us", waits),
    ] {
        report(name, values);
    }
    for (phase, values) in stages {
        report(&format!("{phase:?}_us"), values);
    }
    fs::remove_dir_all(root).unwrap();
}
