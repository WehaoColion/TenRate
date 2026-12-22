//! Read-only differential check for two independent copies of the same stopped
//! disposable emulator guest. No ADB calls, SQL writes, restore, or migration.
use super::{
    android_snapshot_codec, envelope, header, hex, media_root, readonly, recovered, Connection,
    HashMap, Path, Result, Value, APP_DATA_SCHEMA_VERSION, OWNER, SELECT_ROWS,
};
use rusqlite::params;
use std::{collections::BTreeSet, fs, path::Component};

fn old_layout(db: &Connection) -> Result<()> {
    if db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? != 11
        || db.query_row("SELECT count(*) FROM sqlite_master WHERE name='history_chunk_payload' AND upper(sql) LIKE '%WITHOUT ROWID%'", [], |r| r.get::<_, i64>(0))? != 1
        || db.query_row("SELECT group_concat(name,',') FROM (SELECT name FROM pragma_table_info('history_chunk_reference') WHERE pk>0 ORDER BY pk)", [], |r| r.get::<_, String>(0))? != "workspace_key,history_id,digest"
        || db.query_row("SELECT group_concat(name,',') FROM (SELECT name FROM pragma_index_info('history_chunk_reference_digest') ORDER BY seqno)", [], |r| r.get::<_, String>(0))? != "workspace_key,digest"
    { return Err("Source is not the .93 v11 legacy chunk layout".into()); }
    Ok(())
}

fn current(db: &Connection) -> Result<(Vec<u8>, String)> {
    if db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? != "ok"
        || db.query_row("SELECT count(*) FROM snapshot_quarantine", [], |r| {
            r.get::<_, i64>(0)
        })? != 0
        || db.query_row("SELECT count(*) FROM current_snapshot", [], |r| {
            r.get::<_, i64>(0)
        })? != 1
    {
        return Err("Fixture health/cardinality mismatch".into());
    }
    let (body,schema,rev,items,time,digest,proof): (Vec<u8>,i32,i64,i64,i64,String,String) =
        db.query_row("SELECT CAST(app_data_json AS BLOB),schema_version,revision,item_count,updated_at_epoch_millis,sha256,envelope_sha256 FROM current_snapshot WHERE workspace_key='guest'", [],
        |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?,r.get(5)?,r.get(6)?)))?;
    let prefix=format!("gridtimer-snapshot-envelope-v1\0current_snapshot\0{OWNER}\0{OWNER}\0{schema}\0{rev}\0{items}\0{time}\0");
    if digest != hex(&body) || proof != envelope(&prefix, &body) {
        return Err("Invalid current bytes or envelope".into());
    }
    Ok((body, proof))
}

fn rows_bytes(
    db: &Connection,
    r: &rusqlite::Row<'_>,
    cache: &mut HashMap<Vec<u8>, Vec<u8>>,
) -> Result<Vec<u8>> {
    let id: i64 = r.get(0)?;
    let enc: i32 = r.get(8)?;
    if r.get_ref(1)?.as_str()? != OWNER || id <= 0 {
        return Err("Dedicated guest fixture required".into());
    }
    let prefix = header(id, OWNER, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?);
    let raw = recovered(db, r, cache)?;
    let digest = hex(&raw);
    let proof = envelope(&prefix, &raw);
    if r.get_ref(6)?.as_str()? != digest
        || r.get_ref(7)?.as_str()? != proof
        || (enc == 1
            && !android_snapshot_codec::verify(
                r.get_ref(9)?.as_blob()?,
                &prefix,
                &digest,
                &proof,
                APP_DATA_SCHEMA_VERSION,
                &[],
            ))
    {
        return Err(format!("Row {id}: stored identity or payload mismatch").into());
    }
    if enc == 2 {
        let ids: Vec<u8> = db.query_row(
            "SELECT ordered_ids FROM history_chunk_manifest WHERE workspace_key=? AND history_id=?",
            params![OWNER, id],
            |r| r.get(0),
        )?;
        let plan: BTreeSet<Vec<u8>> = ids.chunks_exact(32).map(<[u8]>::to_vec).collect();
        let mut q = db.prepare(
            "SELECT digest FROM history_chunk_reference WHERE workspace_key=? AND history_id=?",
        )?;
        let refs: BTreeSet<Vec<u8>> = q
            .query_map(params![OWNER, id], |r| r.get::<_, Vec<u8>>(0))?
            .collect::<std::result::Result<_, _>>()?;
        if ids.len() % 32 != 0 || plan.is_empty() || plan != refs {
            return Err(format!("Row {id}: chunk ownership mismatch").into());
        }
    }
    Ok(raw)
}

fn attachment_hits(v: &Value, target: &str, out: &mut BTreeSet<(String, u64)>) -> Result<()> {
    match v {
        Value::Object(o) => {
            if let Some(Value::Array(all)) = o.get("attachments") {
                for a in all {
                    if a.get("sha256").and_then(Value::as_str) == Some(target) {
                        let name = a["fileName"].as_str().ok_or("Incomplete attachment")?;
                        let mut c = Path::new(name).components();
                        if !matches!(c.next(), Some(Component::Normal(_)))
                            || c.next().is_some()
                            || name.contains(['\\', '/'])
                            || name.starts_with('.')
                            || name.is_empty()
                        {
                            return Err("Unsafe media basename".into());
                        }
                        out.insert((
                            name.into(),
                            a["sizeBytes"].as_u64().ok_or("Missing length")?,
                        ));
                    }
                }
            }
            for x in o.values() {
                attachment_hits(x, target, out)?;
            }
        }
        Value::Array(a) => {
            for x in a {
                attachment_hits(x, target, out)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn mentions(v: &Value, token: &str) -> bool {
    match v {
        Value::String(s) => s.contains(token),
        Value::Object(o) => o
            .iter()
            .any(|(k, v)| k.contains(token) || mentions(v, token)),
        Value::Array(a) => a.iter().any(|v| mentions(v, token)),
        _ => false,
    }
}

fn file_bytes(db: &Path, name: &str, size: u64, target: &str) -> Result<Vec<u8>> {
    let base = media_root(db)?;
    let p = base.join(name);
    if p.canonicalize()? != p
        || !fs::symlink_metadata(&p)?.is_file()
        || size == 0
        || size > 32 * 1024 * 1024
        || fs::metadata(&p)?.len() != size
    {
        return Err("Missing, nonregular or unexpected witness media".into());
    }
    let b = fs::read(&p)?;
    if b.len() as u64 != size || hex(&b) != target {
        return Err("Historical attachment bytes changed".into());
    }
    Ok(b)
}

pub fn compare(before: &Path, after: &Path, target: &str) -> Result<()> {
    if target.len() != 64
        || !target
            .bytes()
            .all(|v| v.is_ascii_digit() || (b'a'..=b'f').contains(&v))
    {
        return Err("Expected independent lowercase fixture file SHA-256".into());
    }
    let old_path = before.canonicalize()?;
    let new_path = after.canonicalize()?;
    if old_path == new_path || old_path.parent() == new_path.parent() {
        return Err("Use separate stopped fixture copies".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let a = fs::metadata(&old_path)?;
        let b = fs::metadata(&new_path)?;
        if a.ino() == b.ino() && a.dev() == b.dev() {
            return Err("Snapshots refer to the same file".into());
        }
    }
    let old = readonly(&old_path)?;
    let new = readonly(&new_path)?;
    old_layout(&old)?;
    if new.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? < 11 {
        return Err("Candidate schema predates baseline".into());
    }
    let bytes = current(&old)?;
    if bytes != current(&new)? {
        return Err("Current payload changed; cannot count this stage as passing".into());
    }
    let current_json: Value = serde_json::from_slice(&bytes.0)?;
    if mentions(&current_json, target) {
        return Err("Not history-only: digest remains in current snapshot".into());
    }
    let mut q1 = old.prepare(SELECT_ROWS)?;
    let mut q2 = new.prepare(SELECT_ROWS)?;
    let mut l = q1.query([])?;
    let mut r = q2.query([])?;
    let mut c1 = HashMap::new();
    let mut c2 = HashMap::new();
    let mut total = 0usize;
    let mut old_chunks = 0usize;
    let mut witnesses = BTreeSet::new();
    while let Some(a) = l.next()? {
        let b = r.next()?.ok_or("Lost old history row")?;
        for col in 0..8 {
            if a.get_ref(col)? != b.get_ref(col)? {
                return Err(format!("History identity mismatch at ordinal {total}").into());
            }
        }
        let x = rows_bytes(&old, a, &mut c1)?;
        let y = rows_bytes(&new, b, &mut c2)?;
        if x != y {
            return Err(format!("History changed at ordinal {total}").into());
        }
        if a.get::<_, i32>(8)? == 2 {
            old_chunks += 1;
            attachment_hits(&serde_json::from_slice(&x)?, target, &mut witnesses)?;
        }
        total += 1;
    }
    if r.next()?.is_some() {
        return Err("Unexpected candidate history rows; repeat isolated capture".into());
    }
    if old_chunks == 0 || witnesses.is_empty() {
        return Err(
            "Need an actual .93 chunk-encoded history row containing the historical-only file"
                .into(),
        );
    }
    for (name, size) in &witnesses {
        if mentions(&current_json, name) {
            return Err("Not history-only: media name remains in current snapshot".into());
        }
        if file_bytes(&old_path, name, *size, target)?
            != file_bytes(&new_path, name, *size, target)?
        {
            return Err("File bytes differ".into());
        }
    }
    println!("history_rows={total} preexisting_v11_chunk_rows={old_chunks} exclusive_media={} exact_payloads=true exact_exclusive_media=true",witnesses.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;
    use sha2::{Digest, Sha256};
    use std::{
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn fixture(root: &Path, has_current_ref: bool) -> Result<(PathBuf, String)> {
        let path = root.join("databases/app_state.db");
        fs::create_dir_all(path.parent().unwrap())?;
        let dir = root.join("files/note_media/guest");
        fs::create_dir_all(&dir)?;
        let payload = b"demo-only";
        let target = hex(payload);
        fs::write(dir.join("note_2.docx"), payload)?;
        let c: Value = if has_current_ref {
            serde_json::json!({"schemaVersion":15,"notes":[{"versions":[{"attachments":[{"fileName":"note_2.docx","sha256":target}]}]}]})
        } else {
            serde_json::json!({"schemaVersion":15,"notes":[]})
        };
        let cur = c.to_string();
        let hist=serde_json::json!({"schemaVersion":15,"notes":[{"attachments":[{"fileName":"note_2.docx","sha256":target,"sizeBytes":payload.len()}]}]}).to_string();
        let db = Connection::open(&path)?;
        db.execute_batch("PRAGMA user_version=11;
        CREATE TABLE current_snapshot(workspace_key TEXT PRIMARY KEY,app_data_json TEXT,schema_version INTEGER,revision INTEGER,item_count INTEGER,updated_at_epoch_millis INTEGER,sha256 TEXT,envelope_sha256 TEXT);
        CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY,workspace_key TEXT,schema_version INTEGER,revision INTEGER,item_count INTEGER,created_at_epoch_millis INTEGER,sha256 TEXT,envelope_sha256 TEXT,storage_encoding INTEGER,app_data_json TEXT);
        CREATE TABLE snapshot_quarantine(id INTEGER);
        CREATE TABLE history_chunk_payload(workspace_key TEXT,digest BLOB,payload BLOB,PRIMARY KEY(workspace_key,digest)) WITHOUT ROWID;
        CREATE TABLE history_chunk_manifest(workspace_key TEXT,history_id INTEGER,raw_bytes INTEGER,raw_digest BLOB,ordered_ids BLOB,PRIMARY KEY(workspace_key,history_id)) WITHOUT ROWID;
        CREATE TABLE history_chunk_reference(workspace_key TEXT,history_id INTEGER,digest BLOB,PRIMARY KEY(workspace_key,history_id,digest)) WITHOUT ROWID;
        CREATE INDEX history_chunk_reference_digest ON history_chunk_reference(workspace_key,digest);")?;
        let cp =
            "gridtimer-snapshot-envelope-v1\0current_snapshot\0guest\0guest\x0015\x001\x001\x001\0";
        let hp = header(1, OWNER, 15, 1, 1, 1);
        db.execute(
            "INSERT INTO current_snapshot VALUES('guest',?,15,1,1,1,?,?)",
            params![cur, hex(cur.as_bytes()), envelope(cp, cur.as_bytes())],
        )?;
        db.execute("INSERT INTO snapshot_history VALUES(1,'guest',15,1,1,1,?,?,2,'!gridtimer-history-chunks-v1')",params![hex(hist.as_bytes()),envelope(&hp,hist.as_bytes())])?;
        let id = Sha256::digest(hist.as_bytes()).to_vec();
        db.execute(
            "INSERT INTO history_chunk_payload VALUES('guest',?,?)",
            params![id, hist.as_bytes()],
        )?;
        db.execute(
            "INSERT INTO history_chunk_manifest VALUES('guest',1,?,?,?)",
            params![hist.len() as i64, id, id],
        )?;
        db.execute(
            "INSERT INTO history_chunk_reference VALUES('guest',1,?)",
            [&id],
        )?;
        Ok((path, target))
    }

    fn scratch(label: &str) -> Result<PathBuf> {
        let n = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let p = std::env::temp_dir().join(format!(
            "tenrate-test-only-v11-{}-{label}-{n}",
            std::process::id()
        ));
        fs::create_dir(&p)?;
        Ok(p)
    }

    #[test]
    fn compares_bytes_and_rejects_tampering_reference_loss_and_nonexclusive_fixture() -> Result<()>
    {
        let dir = scratch("readback")?;
        let (a, t) = fixture(&dir.join("old"), false)?;
        let (b, _) = fixture(&dir.join("new"), false)?;
        assert!(compare(&a, &a, &t).is_err());
        compare(&a, &b, &t)?;
        let f = media_root(&b)?.join("note_2.docx");
        fs::write(&f, b"demo-Olly")?;
        assert!(compare(&a, &b, &t).is_err());
        fs::write(&f, b"demo-only")?;
        let db = Connection::open(&b)?;
        db.execute("DELETE FROM history_chunk_reference", [])?;
        assert!(compare(&a, &b, &t).is_err());
        let (c, _) = fixture(&dir.join("current-old"), true)?;
        let (d, _) = fixture(&dir.join("current-new"), true)?;
        assert!(compare(&c, &d, &t).is_err());
        let (e, _) = fixture(&dir.join("missing-row"), false)?;
        Connection::open(&e)?.execute("DELETE FROM snapshot_history", [])?;
        assert!(compare(&a, &e, &t).is_err());
        let (g, _) = fixture(&dir.join("changed-chunk"), false)?;
        Connection::open(&g)?.execute(
            "UPDATE history_chunk_payload SET payload=zeroblob(length(payload))",
            [],
        )?;
        assert!(compare(&a, &g, &t).is_err());
        Ok(())
    }

    #[test]
    fn physical_conversion_can_preserve_exact_content_but_raw_only_baseline_cannot_pass(
    ) -> Result<()> {
        let dir = scratch("conversion")?;
        let (a, t) = fixture(&dir.join("old"), false)?;
        let (b, _) = fixture(&dir.join("new"), false)?;
        let db = Connection::open(&b)?;
        db.execute_batch("UPDATE snapshot_history SET app_data_json=(SELECT CAST(payload AS TEXT) FROM history_chunk_payload),storage_encoding=0; DELETE FROM history_chunk_manifest; DELETE FROM history_chunk_reference; DELETE FROM history_chunk_payload;")?;
        compare(&a, &b, &t)?;
        assert!(compare(&b, &a, &t).is_err());
        Ok(())
    }
}
