//! Optional allocation diagnostic, independent of both Android release gates.
use std::{fs, path::Path};

// This is supplementary attribution, not an input to either acceptance gate.
// Only sample the stopped emulator after its exact fixture bytes were verified.
// Never delay a timed save, checkpoint the WAL or reuse an older measurement.
pub fn verified_pages(root: &Path, phase: &str, database: &str) {
    let script = format!(
        "test \"$(getprop ro.boot.qemu)\" = 1 || test \"$(getprop ro.kernel.qemu)\" = 1 || exit 1; \
         exec /data/local/tmp/tenrate_history_readback --growth-pages '{}'",
        database.replace('\'', "'\\''")
    );
    let output = std::process::Command::new("timeout")
        .args(["-k", "2s", "15s", "adb", "-e", "shell", "-T", &script])
        .output()
        .ok()
        .filter(|v| v.status.success())
        .and_then(|v| String::from_utf8(v.stdout).ok());
    let report = page_report(output.as_deref());
    if fs::write(root.join(format!("sqlite_pages_{phase}.txt")), report).is_err() {
        eprintln!("SQLite page diagnostic could not be written");
    }
}

pub fn page_report(raw: Option<&str>) -> String {
    // The verifier emits only compile-time labels and non-negative integers.
    // Never forward stderr, arbitrary schema names, SQL rows or a partial reply.
    const FIELDS: &[&str] = &[
        "dbstat_version",
        "page_size_bytes",
        "snapshot_page_bytes",
        "btree_page_bytes",
        "freelist_page_bytes",
        "unattributed_page_bytes",
        "within_btree_unused_bytes",
        "current_snapshot_table_page_bytes",
        "current_snapshot_index_page_bytes",
        "snapshot_history_table_page_bytes",
        "snapshot_history_index_page_bytes",
        "history_chunk_payload_table_page_bytes",
        "history_chunk_payload_index_page_bytes",
        "history_chunk_manifest_table_page_bytes",
        "history_chunk_manifest_index_page_bytes",
        "history_chunk_reference_table_page_bytes",
        "history_chunk_reference_index_page_bytes",
        "snapshot_quarantine_table_page_bytes",
        "snapshot_quarantine_index_page_bytes",
        "other_table_page_bytes",
        "other_index_page_bytes",
        "payload_without_rowid",
        "legacy_reference_index",
        "history_rows",
        "chunked_rows",
        "logical_inline_raw_bytes",
        "logical_inline_packed_bytes",
        "logical_inline_marker_bytes",
        "logical_stored_chunk_bytes",
        "logical_ordered_ids_bytes",
        "logical_expanded_chunk_bytes",
        "chunk_reference_rows",
    ];
    let raw = raw.unwrap_or_default().trim();
    let valid = raw.lines().count() == FIELDS.len()
        && raw.lines().next() == Some("dbstat_version=1")
        && raw.lines().zip(FIELDS).all(|(line, key)| {
            line.split_once('=').is_some_and(|(label, value)| {
                label == *key
                    && value.bytes().all(|b| b.is_ascii_digit())
                    && value.parse::<u64>().is_ok()
            })
        });
    if !valid {
        return "dbstat=unavailable\n".into();
    }
    format!("dbstat=available\n\
        # Snapshot pages = B-trees + freelist + unattributed. Unused space is inside B-trees.\n\
        # Logical lengths are separate, not reclaimable bytes. See storage_*.txt for allocated KiB and WAL/SHM lengths.\n\
        {raw}\n")
}
