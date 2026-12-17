//! Extra, non-gating diagnostic for the signed emulator's fixed-size edit fixture.
//! Bundled SQLite supplies dbstat even if Android's sqlite3 shell omits it.
//! Keep all measurements in one short-lived READ_ONLY, query_only snapshot.
use super::{readonly, Result};
use std::{fmt::Write, path::Path};

// Never emit an object name from sqlite_schema. Charge even implicit rowid
// UNIQUE indexes to their owning table, and count each physical tree once.
const GROUPS: [&str; 7] = [
    "current_snapshot",
    "snapshot_history",
    "history_chunk_payload",
    "history_chunk_manifest",
    "history_chunk_reference",
    "snapshot_quarantine",
    "other",
];

pub fn report(database: &Path) -> Result<String> {
    let db = readonly(database)?;
    let scalar = |sql: &str| -> Result<u64> {
        let n = db.query_row(sql, [], |r| r.get::<_, i64>(0))?;
        Ok(u64::try_from(n)?)
    };
    let size = scalar("PRAGMA page_size")?;
    let total = scalar("PRAGMA page_count")?;
    let free = scalar("PRAGMA freelist_count")?;
    let mut trees = [[0_u64; 2]; GROUPS.len()];
    let mut btree = 0_u64;
    let mut unused = 0_u64;
    let mut objects = db.prepare(
        "SELECT coalesce(s.tbl_name,''),s.type IS 'index',d.pgsize,d.unused
         FROM dbstat('main',1) d LEFT JOIN main.sqlite_schema s ON s.name=d.name",
    )?;
    let mut rows = objects.query([])?;
    while let Some(row) = rows.next()? {
        let name = row.get_ref(0)?.as_str()?;
        let index = usize::from(row.get::<_, bool>(1)?);
        let bytes = u64::try_from(row.get::<_, i64>(2)?)?;
        let slack = u64::try_from(row.get::<_, i64>(3)?)?;
        if size == 0 || bytes == 0 || bytes % size != 0 || slack > bytes {
            return Err("Invalid dbstat page accounting".into());
        }
        let group = GROUPS
            .iter()
            .position(|&n| n == name)
            .unwrap_or(GROUPS.len() - 1);
        btree = btree.checked_add(bytes).ok_or("Page total overflow")?;
        unused = unused.checked_add(slack).ok_or("Slack total overflow")?;
        trees[group][index] += bytes;
    }
    if trees[..GROUPS.len() - 1].iter().any(|row| row[0] == 0) {
        return Err("Missing expected growth fixture tree".into());
    }
    let snapshot = total.checked_mul(size).ok_or("Page size overflow")?;
    let freelist = free.checked_mul(size).ok_or("Freelist overflow")?;
    // Includes pointer-map / reserved pages, not a second pool of free pages.
    let unattributed = snapshot
        .checked_sub(freelist)
        .and_then(|v| v.checked_sub(btree))
        .ok_or("Page categories exceed snapshot")?;
    let mut out = format!(
        "dbstat_version=1\npage_size_bytes={size}\nsnapshot_page_bytes={snapshot}\n\
         btree_page_bytes={btree}\nfreelist_page_bytes={freelist}\n\
         unattributed_page_bytes={unattributed}\nwithin_btree_unused_bytes={unused}\n"
    );
    for (key, [table, index]) in GROUPS.into_iter().zip(trees) {
        writeln!(out, "{key}_table_page_bytes={table}")?;
        writeln!(out, "{key}_index_page_bytes={index}")?;
    }
    // Separate sums avoid multiplying a shared chunk by its reference count.
    // Inline markers, expanded source bytes and physical pages are NOT additive.
    let mut statement = db.prepare(
        "SELECT
          (SELECT wr FROM pragma_table_list WHERE schema='main' AND name='history_chunk_payload') AS payload_without_rowid,
          EXISTS(SELECT 1 FROM main.sqlite_schema WHERE type='index' AND name='history_chunk_reference_digest') AS legacy_reference_index,
          count(*) AS history_rows,
          count(*) FILTER(WHERE storage_encoding=2) AS chunked_rows,
          coalesce(sum(length(CAST(app_data_json AS BLOB))) FILTER(WHERE storage_encoding=0),0) AS logical_inline_raw_bytes,
          coalesce(sum(length(CAST(app_data_json AS BLOB))) FILTER(WHERE storage_encoding=1),0) AS logical_inline_packed_bytes,
          coalesce(sum(length(CAST(app_data_json AS BLOB))) FILTER(WHERE storage_encoding=2),0) AS logical_inline_marker_bytes,
          (SELECT coalesce(sum(length(payload)),0) FROM history_chunk_payload) AS logical_stored_chunk_bytes,
          (SELECT coalesce(sum(length(ordered_ids)),0) FROM history_chunk_manifest) AS logical_ordered_ids_bytes,
          (SELECT coalesce(sum(raw_bytes),0) FROM history_chunk_manifest) AS logical_expanded_chunk_bytes,
          (SELECT count(*) FROM history_chunk_reference) AS chunk_reference_rows
         FROM snapshot_history",
    )?;
    let mut metrics = statement.query([])?;
    let logical = metrics.next()?.ok_or("Missing logical metrics")?;
    for (i, name) in logical.as_ref().column_names().iter().enumerate() {
        writeln!(out, "{name}={}", u64::try_from(logical.get::<_, i64>(i)?)?)?;
    }
    Ok(out)
}

#[cfg(test)]
#[allow(dead_code)] // Reuse the exact host decoder, not ADB, in fixture tests.
#[path = "../../../../../tools/android_storage_page_report.rs"]
mod host;

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use std::{collections::BTreeMap, fs};

    #[test]
    fn page_report_round_trip_on_fresh_and_legacy_layouts_is_read_only() -> Result<()> {
        let dir = std::env::temp_dir().join(format!("tenrate-pages-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let file = dir.join("fixture.db");
        assert!(report(&file).is_err() && !file.exists());
        for old in [false, true] {
            let db = Connection::open(&file)?;
            db.execute_batch(&format!(
                "PRAGMA page_size=4096;
                 PRAGMA auto_vacuum=INCREMENTAL;
                 CREATE TABLE current_snapshot(workspace_key TEXT PRIMARY KEY,app_data_json TEXT);
                 CREATE TABLE snapshot_quarantine(id INTEGER PRIMARY KEY);
                 CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY,storage_encoding INTEGER,app_data_json TEXT);
                 CREATE INDEX history_encoding_queue ON snapshot_history(storage_encoding,id);
                 CREATE TABLE history_chunk_payload(workspace_key TEXT,digest BLOB,payload BLOB,
                     PRIMARY KEY(workspace_key,digest)){};
                 CREATE TABLE history_chunk_manifest(history_id INTEGER PRIMARY KEY,raw_bytes INTEGER,ordered_ids BLOB);
                 CREATE TABLE history_chunk_reference(workspace_key TEXT, history_id INTEGER, digest BLOB,
                     PRIMARY KEY(workspace_key,{})) WITHOUT ROWID;
                 CREATE TABLE private_table_name(content);
                 INSERT INTO private_table_name VALUES(zeroblob(30000));
                 DELETE FROM private_table_name;
                 INSERT INTO current_snapshot VALUES('private_owner','private_body');
                 INSERT INTO snapshot_history VALUES(1,0,'中'),(2,1,'packed'),
                      (3,2,'!gridtimer-history-chunks-v1'),(4,2,'!gridtimer-history-chunks-v1');
                 INSERT INTO history_chunk_payload VALUES('private_owner',zeroblob(32),zeroblob(2048));
                 INSERT INTO history_chunk_manifest VALUES(3,2048,zeroblob(32)),(4,2048,zeroblob(32));
                 INSERT INTO history_chunk_reference VALUES('private_owner',3,zeroblob(32)),
                     ('private_owner',4,zeroblob(32));",
                if old { " WITHOUT ROWID" } else { "" },
                if old { "history_id,digest" } else { "digest,history_id" },
            ))?;
            if old {
                db.execute_batch("CREATE INDEX history_chunk_reference_digest ON history_chunk_reference(workspace_key,digest)")?;
            }
            drop(db);
            let before = fs::read(&file)?;
            let raw = report(&file)?;
            let text = host::page_report(Some(&raw));
            assert!(text.starts_with("dbstat=available\n"), "{raw}");
            assert!(!text.contains("private_"));
            let fields: BTreeMap<_, _> = raw
                .lines()
                .map(|line| {
                    let (k, v) = line.split_once('=').unwrap();
                    (k, v.parse::<u64>().unwrap())
                })
                .collect();
            assert_eq!(fields["payload_without_rowid"], u64::from(old));
            assert_eq!(fields["legacy_reference_index"], u64::from(old));
            assert_eq!(fields["history_chunk_reference_index_page_bytes"] > 0, old);
            assert_eq!(fields["history_chunk_payload_index_page_bytes"] > 0, !old);
            assert_eq!(fields["logical_stored_chunk_bytes"], 2048);
            assert_eq!(fields["logical_expanded_chunk_bytes"], 4096);
            assert_eq!(fields["logical_ordered_ids_bytes"], 64);
            assert_eq!(fields["logical_inline_raw_bytes"], 3);
            assert_eq!(fields["logical_inline_packed_bytes"], 6);
            assert_eq!(fields["chunked_rows"], 2);
            assert_eq!(fields["chunk_reference_rows"], 2);
            assert!(fields["freelist_page_bytes"] > 0);
            assert!(fields["unattributed_page_bytes"] > 0); // Pointer-map page, not free.
            let trees: u64 = fields
                .iter()
                .filter(|(key, _)| {
                    key.ends_with("_table_page_bytes") || key.ends_with("_index_page_bytes")
                })
                .map(|(_, value)| value)
                .sum();
            assert_eq!(trees, fields["btree_page_bytes"]);
            assert_eq!(
                trees + fields["freelist_page_bytes"] + fields["unattributed_page_bytes"],
                before.len() as u64
            );
            assert_eq!(fields["snapshot_page_bytes"], before.len() as u64);
            assert_eq!(fs::read(&file)?, before);
            for bad in [
                None,
                Some("dbstat_version=1\n"),
                Some(&*raw.replace("history_rows=4", "private_owner=4")),
                Some(&*raw.replace("chunked_rows=2", "chunked_rows=-1")),
            ] {
                assert_eq!(host::page_report(bad), "dbstat=unavailable\n");
            }
            // A committed row still in the WAL must appear in the report.
            // The scan itself must not cause a checkpoint, even if the main
            // file alone is far smaller than the visible database image.
            let writer = Connection::open(&file)?;
            writer.execute_batch(
                "PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0;
                INSERT INTO snapshot_history VALUES(5,0,zeroblob(65536));",
            )?;
            let wal = dir.join("fixture.db-wal");
            let journal = fs::read(&wal)?;
            let main = fs::read(&file)?;
            assert!(!journal.is_empty());
            let raw = report(&file)?;
            assert!(raw.lines().any(|v| v == "history_rows=5"));
            assert!(raw.lines().any(|v| v == "logical_inline_raw_bytes=65539"));
            let image = raw
                .lines()
                .find_map(|v| v.strip_prefix("snapshot_page_bytes="))
                .unwrap()
                .parse::<usize>()?;
            assert!(image > main.len());
            assert_eq!(fs::read(&file)?, main);
            assert_eq!(fs::read(&wal)?, journal);
            drop(writer);
            fs::remove_file(&file)?;
        }
        fs::remove_dir(dir)?;
        Ok(())
    }
}
