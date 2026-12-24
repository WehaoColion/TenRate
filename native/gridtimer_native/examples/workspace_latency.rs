//! Deterministic synthetic workspaces. Measures the exported Rust boundary, not a device save.
use gridtimer_native::{
    android_history_chunks::{authenticated_chunk_plan, sha256},
    app_data,
};
use std::{fmt::Write, hint::black_box, time::Instant};

const NOW: i64 = 1_800_000_000_000;
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn fixture(count: usize, profile: &str) -> String {
    let mut raw = String::from(r#"{"schemaVersion":15,"notes":["#);
    if profile != "timer" {
        for i in 0..count {
            if i > 0 {
                raw.push(',');
            }
            if profile == "deletions" && i % 109 == 5 {
                write!(raw,r#"{{"id":"n{i}","title":"插图","content":"<p>文档 {i}</p><img src='note-image://removed{}'><img src='note-image://kept'>","updatedAtEpochMillis":{}"#,i/10,10+i/4).unwrap();
            } else {
                write!(raw,r#"{{"id":"n{i}","title":"重复标题","content":"文档 {} 📝 \"abc\"","updatedAtEpochMillis":{}"#,i%17,10+i/4).unwrap();
            }
            if i % 2 == 1 {
                raw.push_str(r#","kind":"DOCUMENT","document":{"knowledge":{"parentId":"#);
                if i == 1 {
                    raw.push_str("null");
                } else {
                    write!(raw, "\"n{}\"", if i < 401 { i - 2 } else { 1 }).unwrap();
                }
                raw.push_str("}}");
            }
            if i % 53 == 1 {
                raw.push_str(r#","revisions":[{"id":"r0","content":"旧版"},{"id":"r1","kind":"STICKY","content":"old"}]"#);
            }
            if i % 71 == 0 {
                raw.push_str(r#","attachments":[{"id":"image","fileName":"a.png","mimeType":"image/png","width":32,"height":32}]"#);
            }
            if i % 67 == 2 {
                raw.push_str(r#","deletedAtEpochMillis":900000"#);
            }
            if i == 3 {
                write!(
                    raw,
                    r#","accentSeed":"amber","revisions":[{{"id":"long","content":"{}"}}]"#,
                    "中A".repeat(16_384)
                )
                .unwrap();
            }
            raw.push('}');
        }
    }
    if profile == "deletions" {
        raw.push_str(r#"],"tombstones":["#);
        for i in 0..count.div_ceil(10) {
            if i != 0 {
                raw.push(',');
            }
            let kind = if i % 2 == 0 { "noteMedia" } else { "noteAttachment" };
            write!(raw,r#"{{"entityType":"{kind}","entityId":"removed{i}","deletedAtEpochMillis":{}}}"#,100+i).unwrap();
        }
    }
    raw.push_str(r#"],"sessions":["#);
    if profile != "notes" {
        for i in 0..count {
            if i > 0 {
                raw.push(',');
            }
            write!(
                raw,
                r#"{{"id":"s{i}","slotId":{},"durationMillis":600,"endedAtEpochMillis":{}}}"#,
                1 + i % 14,
                1000 + i / 3
            )
            .unwrap();
        }
    }
    raw.push_str(r#"],"financeProfile":{"dailyLedgers":{"2026-01-01":{"incomes":[{"amount":3,"amountMinor":325}]}}}}"#);
    raw
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(),5,"workspace_latency <notes|timer|mixed|deletions> <rows per domain> <samples> <edit|page|validate|plan|start|desktop|merge>");
    let profile = &args[1];
    assert!(matches!(profile.as_str(), "notes" | "mixed" | "timer" | "deletions"));
    let count: usize = args[2].parse().unwrap();
    let samples: usize = args[3].parse().unwrap();
    assert!(samples > 0 && count > 0);
    let op = &args[4];
    let mut raw = fixture(count, profile);
    let peer = (op == "merge").then(|| {
        assert!(matches!(profile.as_str(), "mixed" | "notes"));
        raw = app_data::sanitize_app_data_json(&raw, NOW).unwrap();
        let remote = raw.replacen("文档 0", "异地修改", 1);
        assert_ne!(remote, raw);
        remote
    });
    let prefix =
        "gridtimer-snapshot-envelope-v1\0snapshot_history\x001\0test\x0015\x007\x002\x0099\0";
    let expected = hex(&sha256(raw.as_bytes()));
    let envelope = hex(&sha256(&[prefix.as_bytes(), raw.as_bytes()].concat()));
    let mut times = Vec::new();
    let mut fingerprint = None;
    for _ in 0..samples {
        let start = Instant::now();
        let mut output=match op.as_str() {
            "merge"=>gridtimer_native::sync_core::merge_sync_app_data_json(&raw,peer.as_deref().unwrap(),NOW).unwrap().into_bytes(),
            "edit"=>app_data::upsert_note_app_data_json(&raw,r#"{"id":"n0","title":"修改","content":"输入！","updatedAtEpochMillis":1800000000000}"#,NOW).unwrap().into_bytes(),
            "page"=>app_data::knowledge_container_create_note_json(&raw,"create_page","new","n1","页面",NOW).unwrap().into_bytes(),
            "validate"=>app_data::sanitize_app_data_json(&raw,NOW).unwrap().into_bytes(),
            "desktop"=>app_data::prepare_desktop_timer_mutation(&raw,app_data::DesktopTimerMutation::Start(1),NOW,NOW).unwrap().state_json.into_bytes(),
            "start"=>app_data::start_slot_app_data_json(&raw,1,NOW).unwrap().into_bytes(),
            "plan"=>authenticated_chunk_plan(raw.as_bytes(),prefix,&expected,&envelope,15).unwrap(),
            _=>panic!("unknown operation"),
        };
        times.push(start.elapsed().as_micros());
        if op == "start" || op == "desktop" {
            // Only the nonce of the newly started slot changes between invocations.
            let marker = "\"activeRunId\":\"run-";
            let at =
                std::str::from_utf8(&output).unwrap().find(marker).unwrap() + marker.len() + 32;
            assert_eq!(output[at], b'-');
            assert!(output[at + 1..at + 33].iter().all(u8::is_ascii_hexdigit));
            assert_eq!(output[at + 33], b'"');
            output[at + 1..at + 33].fill(b'0');
        }
        let digest = sha256(black_box(&output));
        if let Some(previous) = fingerprint.replace(digest) {
            assert_eq!(previous, digest);
        }
    }
    times.sort_unstable();
    let p = |pct: usize| times[(pct * samples).div_ceil(100) - 1];
    println!(
        "{profile},{count},{samples},{op},{},{},{},{},{},{},{}",
        raw.len(),
        p(50),
        p(95),
        p(99),
        p(100),
        expected,
        hex(&fingerprint.unwrap())
    );
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status
            .lines()
            .filter(|l| l.starts_with("VmHWM:") || l.starts_with("VmRSS:"))
        {
            eprintln!("{line}");
        }
    }
}
