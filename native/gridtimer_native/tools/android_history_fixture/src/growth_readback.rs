//! Check the real history, not the current note repeated 3,003 times.
//! Raw fixture bytes travel over the ADB pipe only, never into CI artifacts.
use super::{
    android_snapshot_codec, envelope, header, hex, readonly, recovered, HashMap, Path, Result,
    APP_DATA_SCHEMA_VERSION, OWNER, SELECT_ROWS,
};
use std::io::{self, BufRead, Write};

const INITIAL: usize = 3;
const REQUIRED: usize = INITIAL + 3000;

fn as_hex(raw: &[u8]) -> String {
    const DIGITS: &[u8] = b"0123456789ABCDEF";
    let mut s = String::with_capacity(raw.len() * 2);
    for &byte in raw {
        s.push(DIGITS[usize::from(byte >> 4)] as char);
        s.push(DIGITS[usize::from(byte & 15)] as char);
    }
    s
}

fn check(
    database: &Path,
    mut reference: Option<impl BufRead>,
    mut output: impl Write,
) -> Result<()> {
    let db = readonly(database)?;
    let count = if reference.is_some() {
        REQUIRED
    } else {
        INITIAL
    };
    if db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? != "ok"
        || db.query_row("SELECT count(*) FROM snapshot_quarantine", [], |r| {
            r.get::<_, i64>(0)
        })? != 0
    {
        return Err("Growth fixture failed quick_check or quarantined a row".into());
    }
    let mut cache = HashMap::new();
    let mut q = db.prepare(SELECT_ROWS)?;
    let mut rows = q.query([])?;
    let mut line = String::new();
    for ordinal in 1..=count {
        let r = rows
            .next()?
            .ok_or_else(|| format!("Missing history row {ordinal}"))?;
        let id: i64 = r.get(0)?;
        let prefix = header(id, OWNER, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?);
        let bytes = recovered(&db, r, &mut cache)?;
        let digest = hex(&bytes);
        let proof = envelope(&prefix, &bytes);
        if id <= 0
            || r.get_ref(1)?.as_str()? != OWNER
            || r.get_ref(6)?.as_str()? != digest
            || r.get_ref(7)?.as_str()? != proof
            || (r.get::<_, i32>(8)? == 1
                && !android_snapshot_codec::verify(
                    r.get_ref(9)?.as_blob()?,
                    &prefix,
                    &digest,
                    &proof,
                    APP_DATA_SCHEMA_VERSION,
                    &[],
                ))
        {
            return Err(format!("Invalid guest history identity or bytes at row {ordinal}").into());
        }
        let actual = format!("{id}|{digest}|{proof}|{}\n", as_hex(&bytes));
        if let Some(reader) = &mut reference {
            line.clear();
            reader.read_line(&mut line)?;
            if actual != line {
                return Err(format!("Original history mismatch at row {ordinal}").into());
            }
        } else {
            output.write_all(actual.as_bytes())?;
        }
    }
    if rows.next()?.is_some() {
        return Err("Unexpected additional history".into());
    }
    if let Some(mut reader) = reference {
        let current: String = db.query_row(
            "SELECT hex(app_data_json) FROM current_snapshot WHERE workspace_key='guest'",
            [],
            |r| r.get(0),
        )?;
        line.clear();
        reader.read_line(&mut line)?;
        if current.is_empty() || line != format!("{current}\n") || !reader.fill_buf()?.is_empty() {
            return Err("Changed current snapshot or incomplete growth reference".into());
        }
        writeln!(
            output,
            "verified_history_rows={count} current=exact quarantine=0 quick_check=ok"
        )?;
    }
    Ok(())
}

pub fn run(database: &Path, verify: bool) -> Result<()> {
    check(
        database,
        verify.then(|| io::stdin().lock()),
        io::stdout().lock(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::{params, Connection};
    use std::fs;

    #[test]
    fn all_rows_survive_and_same_count_is_not_sufficient() {
        let dir = std::env::temp_dir().join(format!("growth-verify-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("app.db");
        let mut db = Connection::open(&path).unwrap();
        db.execute_batch(
            "CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY,workspace_key,
            schema_version,revision,item_count,created_at_epoch_millis,sha256,envelope_sha256,
            storage_encoding,app_data_json);
            CREATE TABLE snapshot_quarantine(id);
            CREATE TABLE current_snapshot(workspace_key,app_data_json);
            INSERT INTO current_snapshot VALUES('guest','{}');",
        )
        .unwrap();
        let mut oracle = Vec::new();
        for range in [1..=INITIAL, (INITIAL + 1)..=REQUIRED] {
            let seed = *range.end() == INITIAL;
            let tx = db.transaction().unwrap();
            for n in range {
                let id = n as i64;
                let raw = format!(r#"{{"schemaVersion":15,"title":"复盘\n📝","revision":{n}}}"#);
                let p = header(id, OWNER, 15, id, 1, id);
                let d = hex(&raw);
                let e = envelope(&p, raw.as_bytes());
                let packed = n % 100 == 1;
                let stored = if packed {
                    android_snapshot_codec::seal(
                        raw.as_bytes(),
                        &p,
                        &d,
                        &e,
                        APP_DATA_SCHEMA_VERSION,
                        &[17; 32],
                    )
                    .unwrap()
                } else {
                    raw.clone()
                };
                tx.execute(
                    "INSERT INTO snapshot_history VALUES(?1,'guest',15,?1,1,?1,?2,?3,?4,?5)",
                    params![id, d, e, packed, stored],
                )
                .unwrap();
                writeln!(oracle, "{id}|{d}|{e}|{}", as_hex(raw.as_bytes())).unwrap();
            }
            tx.commit().unwrap();
            if seed {
                let mut original = Vec::new();
                check(&path, None::<&[u8]>, &mut original).unwrap();
                assert_eq!(oracle, original);
            }
        }
        oracle.extend_from_slice(b"7B7D\n");
        let verify = |input: &[u8]| check(&path, Some(input), io::sink());
        verify(&oracle).unwrap();
        let mut changed = oracle.clone();
        let first_raw = changed.iter().position(|&b| b == b'\n').unwrap() - 1;
        changed[first_raw] ^= 1;
        assert!(verify(&changed).is_err());
        assert!(verify(&oracle[..oracle.len() - 1]).is_err());
        db.execute_batch("UPDATE snapshot_history SET revision=99999 WHERE id=45")
            .unwrap();
        assert!(verify(&oracle).is_err());
        db.execute_batch(
            "UPDATE snapshot_history SET revision=45 WHERE id=45;
            UPDATE snapshot_history SET app_data_json='{}' WHERE id=401",
        )
        .unwrap();
        assert!(verify(&oracle).is_err());
        db.execute_batch("DELETE FROM snapshot_history WHERE id=401")
            .unwrap();
        assert!(verify(&oracle).is_err());
        drop(db);
        fs::remove_dir_all(dir).unwrap();
    }
}
