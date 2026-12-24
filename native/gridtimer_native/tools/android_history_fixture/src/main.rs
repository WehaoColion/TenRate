//! Host-side fixture builder for the signed APK's real SQLite stress workload.
use ring::digest::{digest, SHA256};
use rusqlite::{params, Connection};
use std::{env, error::Error, fmt::Write, fs, path::Path};

#[cfg(test)]
#[path = "../../../../../tools/android_storage_growth_sql.rs"]
mod growth_sql;
#[cfg(test)]
mod device_sql;
#[cfg(feature = "device-readback")]
mod readback;
#[cfg(feature = "device-readback")]
mod migration_fixture;

fn build(sample: &Path, manifest: &Path, rows: u32) -> Result<(), Box<dyn Error>> {
    let base = fs::read_to_string(sample)?;
    if !(1..(1 << 20)).contains(&rows)
        || base.len() < 16 * 1024
        || !serde_json::from_str::<serde_json::Value>(&base)?.is_object()
    {
        return Err("Invalid AppData fixture size, object or row count".into());
    }
    let mut db = Connection::open(manifest)?;
    let tx = db.transaction()?;
    tx.execute_batch(
        "CREATE TABLE base(payload TEXT NOT NULL);
         CREATE TABLE entries(n INTEGER PRIMARY KEY, suffix TEXT NOT NULL, digest TEXT NOT NULL UNIQUE);",
    )?;
    tx.execute("INSERT INTO base VALUES (?)", [&base])?;
    let prefix_len = base.len();
    let mut bytes = base.into_bytes();
    bytes.resize(prefix_len + 20, b' ');
    let mut hex = String::with_capacity(64);
    {
        let mut insert = tx.prepare("INSERT INTO entries VALUES (?1, ?2, ?3)")?;
        for ordinal in 1..=rows {
            for (index, byte) in bytes[prefix_len..].iter_mut().enumerate() {
                *byte = if ordinal & (1 << (19 - index)) == 0 {
                    b' '
                } else {
                    b'\t'
                };
            }
            hex.clear();
            for byte in digest(&SHA256, &bytes).as_ref() {
                write!(hex, "{byte:02x}")?;
            }
            let suffix = std::str::from_utf8(&bytes[prefix_len..])?;
            insert.execute(params![ordinal, suffix, hex])?;
        }
    }
    tx.commit()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    #[cfg(feature = "device-readback")]
    if let [mode, old_db, new_db, live, history, stage] = args.as_slice() {
        if mode == "--compare-official-stable-v5" {
            return migration_fixture::stable_v5_witness::compare(
                Path::new(old_db), Path::new(new_db),
                live.to_str().ok_or("Invalid live digest")?,
                history.to_str().ok_or("Invalid history digest")?,
                stage.to_str().ok_or("Invalid stable checkpoint")?,
            );
        }
    }
    #[cfg(feature = "device-readback")]
    if let [mode, database] = args.as_slice() {
        if mode == "--growth-pages" {
            print!("{}", migration_fixture::growth_pages::report(Path::new(database))?);
            return Ok(());
        }
        if mode == "--growth-initial" || mode == "--verify-growth" {
            return migration_fixture::growth_readback::run(Path::new(database), mode == "--verify-growth");
        }
    }
    #[cfg(all(target_os = "android", feature = "device-readback"))]
    if let [mode, size] = args.as_slice() {
        if mode == "--reserve-migration-space" {
            return migration_fixture::reserve_space(size.to_str().ok_or("Invalid size")?.parse()?);
        }
    }
    #[cfg(feature = "device-readback")]
    if let [mode, database, manifest, rows] = args.as_slice() {
        if mode == "--compare-frozen-v11" {
            return migration_fixture::legacy_witness::compare(Path::new(database), Path::new(manifest), rows.to_str().ok_or("Missing exclusive media digest")?);
        }
        if mode == "--seed-migration" {
            return migration_fixture::seed(Path::new(database), Path::new(manifest), rows.to_str().ok_or("Invalid original digest")?);
        }
        if mode == "--verify-migration" {
            return migration_fixture::verify(Path::new(database), Path::new(manifest), rows.to_str().ok_or("Invalid recovery stage")?);
        }
        if mode == "--verify-stopped" {
            let count = rows.to_str().ok_or("Invalid history row count")?.parse()?;
            let receipt = readback::verify(Path::new(database), Path::new(manifest), count)?;
            println!("verified_rows={} plain={} packed={} payload_bytes={} quick_check=ok",
                receipt.plain + receipt.packed, receipt.plain, receipt.packed, receipt.bytes);
            return Ok(());
        }
    }
    let [sample, manifest, rows] = args.as_slice() else {
        return Err("Usage: android_history_fixture SAMPLE_JSON MANIFEST_SQLITE ROWS".into());
    };
    let rows = rows.to_str().ok_or("Invalid history row count")?.parse()?;
    build(Path::new(sample), Path::new(manifest), rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device_sql::{insert_history_sql, verify_history_sql};
    use rusqlite::OpenFlags;
    use sha2::{Digest, Sha256};

    #[test]
    fn exact_device_queries_reject_changed_bytes_and_missing_or_duplicate_ordinals() {
        let dir = env::temp_dir().join(format!("tenrate-fixture-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let sample = dir.join("seed.json");
        let manifest = dir.join("expected.sqlite");
        let app = dir.join("app.sqlite");
        let mut seed = r#"{"schemaVersion":15,"title":"换行\n😀"}"#.as_bytes().to_vec();
        seed.resize(seed.len() + 16 * 1024, b' ');
        fs::write(&sample, &seed).unwrap();
        build(&sample, &manifest, 97).unwrap();
        let file = manifest.to_str().unwrap().replace('\'', "''");
        {
            let c = Connection::open(&app).unwrap();
            c.execute_batch(
                "CREATE TABLE snapshot_history(workspace_key,schema_version,revision,item_count,app_data_json,sha256,envelope_sha256,created_at_epoch_millis,storage_encoding INTEGER NOT NULL DEFAULT 0);
                 CREATE TABLE current_snapshot(workspace_key,schema_version,revision,item_count,updated_at_epoch_millis);
                 INSERT INTO current_snapshot VALUES('guest',15,1,0,1000);",
            ).unwrap();
        }
        for (first, last) in [(1, 48), (49, 97)] {
            Connection::open(&app)
                .unwrap()
                .execute_batch(&insert_history_sql(&file, 97, first, last))
                .unwrap();
        }
        let receipt = || {
            let c = Connection::open_with_flags(&app, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
            let sql = verify_history_sql(&file, 97, (seed.len() + 20) as u64);
            let (attach, query) = sql.split_once(';').unwrap();
            c.execute_batch(attach).unwrap();
            c.query_row(query, [], |row| row.get::<_, String>(0)).unwrap()
        };
        assert_eq!(receipt(), "97:97");
        #[cfg(feature = "device-readback")]
        {
            // Replay the signed API 35/36 failure: the database was intact but
            // seeding had removed the independent manifest before readback.
            let retained = dir.join("retained.sqlite");
            fs::rename(&manifest, &retained).unwrap();
            let missing = readback::verify(&app, &manifest, 97).err().expect("missing reference must fail");
            assert!(matches!(missing.downcast_ref::<rusqlite::Error>(),
                Some(rusqlite::Error::SqliteFailure(e, _)) if e.code == rusqlite::ErrorCode::CannotOpen));
            assert!(!manifest.exists());
            fs::rename(&retained, &manifest).unwrap();
            let plain = readback::verify(&app, &manifest, 97).unwrap();
            assert_eq!((plain.plain, plain.packed, plain.bytes), (97, 0, 97 * (seed.len() + 20) as u64));
            // Exercise the original app's sealed representation after changing
            // the current snapshot timestamp, as a later UI save would do.
            let db = Connection::open(&app).unwrap();
            let (raw, digest, stamp): (String, String, i64) = db.query_row(
                "SELECT app_data_json,sha256,created_at_epoch_millis FROM snapshot_history WHERE rowid=37",
                [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).unwrap();
            let fields = ["gridtimer-snapshot-envelope-v1", "snapshot_history", "37", "guest", "15", "1", "0"];
            let prefix = format!("{}\0{stamp}\0", fields.join("\0"));
            let packed = gridtimer_native::android_snapshot_codec::seal(
                raw.as_bytes(), &prefix, &digest, "", 15, &[42; 32]).unwrap();
            db.execute("UPDATE snapshot_history SET app_data_json=?1,storage_encoding=1 WHERE rowid=37", [&packed]).unwrap();
            db.execute("UPDATE current_snapshot SET updated_at_epoch_millis=5000", []).unwrap();
            drop(db);
            let reopened = readback::verify(&app, &manifest, 97).unwrap();
            assert_eq!((reopened.plain, reopened.packed), (96, 1));
            let db = Connection::open(&app).unwrap();
            db.execute("UPDATE snapshot_history SET app_data_json=app_data_json||'x' WHERE rowid=37", []).unwrap();
            assert!(readback::verify(&app, &manifest, 97).is_err());
            db.execute("UPDATE snapshot_history SET app_data_json=?1,storage_encoding=0 WHERE rowid=37", [&raw]).unwrap();
            db.execute("UPDATE snapshot_history SET revision=2 WHERE rowid=19", []).unwrap();
            assert!(readback::verify(&app, &manifest, 97).is_err());
            db.execute("UPDATE snapshot_history SET revision=1 WHERE rowid=19", []).unwrap();
            db.execute("UPDATE current_snapshot SET updated_at_epoch_millis=1000", []).unwrap();
        }
        {
            let db = Connection::open(&app).unwrap();
            let mut select = db.prepare("SELECT app_data_json,sha256 FROM snapshot_history").unwrap();
            let mut rows = select.query([]).unwrap();
            while let Some(row) = rows.next().unwrap() {
                let raw: String = row.get(0).unwrap();
                let stored: String = row.get(1).unwrap();
                assert_eq!(raw.len(), seed.len() + 20);
                let json: serde_json::Value = serde_json::from_str(&raw).unwrap();
                assert_eq!(json["schemaVersion"], 15);
                assert_eq!(format!("{:x}", Sha256::digest(raw.as_bytes())), stored);
            }
            let distinct: i64 = db.query_row(
                "SELECT count(DISTINCT sha256) FROM snapshot_history",
                [], |row| row.get(0),
            ).unwrap();
            assert_eq!(distinct, 97);
            db.execute("UPDATE snapshot_history SET app_data_json=app_data_json||char(9) WHERE rowid=1", []).unwrap();
            assert_eq!(receipt(), "96:96");
            db.execute_batch("DELETE FROM snapshot_history WHERE rowid=1; INSERT INTO snapshot_history SELECT * FROM snapshot_history WHERE rowid=2;").unwrap();
            assert_eq!(receipt(), "97:96");
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod growth_receipt_tests {
    use super::*;

    #[test]
    fn actual_sql_separates_repeated_multibyte_content_from_live_and_version_bytes() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE current_snapshot(workspace_key TEXT, app_data_json TEXT)").unwrap();
        let data = serde_json::json!({"notes":[{"title":"a'b","document":{"blocks":[{"text":"文😀"}]},
            "versions":[{"document":{"blocks":[{"text":"文😀"}]}},{"content":"ab"}],
            "revisions":[{"content":"ab"}]},{"title":"other","content":"unrelated"}]});
        for owner in ["guest", "other"] {
            db.execute("INSERT INTO current_snapshot VALUES(?1,?2)", params![owner, data.to_string()]).unwrap();
        }
        let got = db.query_row(&growth_sql::authored_bytes("a'b"), [], |row|
            (0..7).map(|i| row.get::<_, i64>(i)).collect::<rusqlite::Result<Vec<_>>>()).unwrap();
        assert_eq!(got, [1, 7, 2, 1, 18, 9, 9]);
    }
}
