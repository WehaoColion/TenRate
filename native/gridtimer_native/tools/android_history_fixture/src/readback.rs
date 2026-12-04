//! Read the signed app's real SQLite file while its process is stopped.
//! The original AppData payload and independent digests live in the fixture manifest.
use gridtimer_native::{android_snapshot_codec, app_data::APP_DATA_SCHEMA_VERSION};
use rusqlite::{params, types::ValueRef, Connection, OpenFlags};
use sha2::{Digest, Sha256};
use std::{error::Error, path::Path};

pub struct Receipt {
    pub plain: u64,
    pub packed: u64,
    pub bytes: u64,
}

pub fn verify(database: &Path, manifest: &Path, count: u32) -> Result<Receipt, Box<dyn Error>> {
    if !(1..(1 << 20)).contains(&count) {
        return Err("Invalid fixture row count".into());
    }
    let db = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.execute("ATTACH DATABASE ?1 AS fixture", [manifest.to_str().ok_or("Invalid manifest path")?])?;
    db.execute_batch("PRAGMA query_only=ON; BEGIN")?;
    let seed: (i32, i64, i32, i64, i64) = db.query_row(
        "SELECT schema_version,revision,item_count,updated_at_epoch_millis,first_id FROM fixture.seed",
        [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
    )?;
    let (schema, revision, items, updated, first_id) = seed;
    let mut expected: Vec<u8> = db.query_row("SELECT CAST(payload AS BLOB) FROM fixture.base", [], |r| r.get(0))?;
    let prefix_len = expected.len();
    if first_id <= 0 || prefix_len < 16 * 1024 || prefix_len > 2 * 1024 * 1024 ||
        !serde_json::from_slice::<serde_json::Value>(&expected)?.is_object() {
        return Err("Invalid fixture header or payload".into());
    }
    expected.resize(prefix_len + 20, b' ');
    let last_id = first_id.checked_add(i64::from(count) - 1).ok_or("History ID overflow")?;
    let mut receipt = Receipt { plain: 0, packed: 0, bytes: 0 };
    {
        let mut query = db.prepare("SELECT h.rowid,h.workspace_key,h.schema_version,h.revision,h.item_count,
            h.created_at_epoch_millis,h.sha256,h.envelope_sha256,h.storage_encoding,h.app_data_json,e.digest
            FROM snapshot_history h LEFT JOIN fixture.entries e ON e.n=h.rowid-?1+1
            WHERE h.rowid BETWEEN ?1 AND ?2 ORDER BY h.rowid")?;
        let mut rows = query.query(params![first_id, last_id])?;
        for ordinal in 1..=count {
            let row = rows.next()?.ok_or("Missing original history row")?;
            let id: i64 = row.get(0)?;
            let stamp = updated.checked_sub(i64::from(count - ordinal)).ok_or("History timestamp underflow")?;
            if id != first_id + i64::from(ordinal - 1) || row.get_ref(1)?.as_str()? != "guest" ||
                row.get::<_, i32>(2)? != schema || row.get::<_, i64>(3)? != revision ||
                row.get::<_, i32>(4)? != items || row.get::<_, i64>(5)? != stamp ||
                !row.get_ref(7)?.as_str()?.is_empty() {
                return Err(format!("History identity or metadata changed at ordinal {ordinal}").into());
            }
            let stored = match row.get_ref(9)? {
                ValueRef::Text(bytes) => bytes,
                _ => return Err(format!("Invalid payload type at ordinal {ordinal}").into()),
            };
            for (i, byte) in expected[prefix_len..].iter_mut().enumerate() {
                *byte = if ordinal & (1 << (19 - i)) == 0 { b' ' } else { b'\t' };
            }
            let digest = row.get_ref(6)?.as_str()?;
            if digest != row.get_ref(10)?.as_str()? || digest != format!("{:x}", Sha256::digest(&expected)) {
                return Err(format!("Independent digest mismatch at ordinal {ordinal}").into());
            }
            let matches = match row.get::<_, i32>(8)? {
                0 => {
                    receipt.plain += 1;
                    stored == expected.as_slice()
                }
                1 => {
                    let prefix = format!("gridtimer-snapshot-envelope-v1\0snapshot_history\0{id}\0guest\0{schema}\0{revision}\0{items}\0{stamp}\0");
                    receipt.packed += 1;
                    android_snapshot_codec::verify(stored, &prefix, digest, "", APP_DATA_SCHEMA_VERSION, &[]) &&
                        android_snapshot_codec::decode(std::str::from_utf8(stored)?, &[], APP_DATA_SCHEMA_VERSION)
                            .is_some_and(|decoded| decoded.as_bytes() == expected.as_slice())
                }
                encoding => return Err(format!("Unsupported encoding {encoding} at ordinal {ordinal}").into()),
            };
            if !matches {
                return Err(format!("Original bytes changed at ordinal {ordinal}").into());
            }
            receipt.bytes += expected.len() as u64;
        }
        if rows.next()?.is_some() { return Err("Unexpected history identity".into()); }
    }
    let status: String = db.query_row("PRAGMA main.quick_check", [], |r| r.get(0))?;
    if status != "ok" { return Err("App database failed quick_check".into()); }
    db.execute_batch("COMMIT")?;
    Ok(receipt)
}
