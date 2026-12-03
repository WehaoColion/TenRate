//! Host-side fixture builder for the signed APK's real SQLite stress workload.
use ring::digest::{digest, SHA256};
use rusqlite::{params, Connection};
use std::{env, error::Error, fmt::Write, fs, path::Path};

#[cfg(test)]
mod device_sql;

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
                "CREATE TABLE snapshot_history(workspace_key,schema_version,revision,item_count,app_data_json,sha256,envelope_sha256,created_at_epoch_millis);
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
