// The app is force-stopped on a fresh emulator fixture. Refuse to discard
// any actual chunk data when reconstructing a pre-chunk Android schema.
pub const EMPTY_CHUNK_FIXTURE_TO_V5: &str = "
    BEGIN IMMEDIATE;
    CREATE TEMP TABLE tenrate_empty_chunk_guard(n INTEGER NOT NULL CHECK(n=0));
    INSERT INTO tenrate_empty_chunk_guard SELECT count(*) FROM sqlite_master WHERE name='history_storage_sweep';
    INSERT INTO tenrate_empty_chunk_guard SELECT count(*) FROM history_chunk_reference;
    INSERT INTO tenrate_empty_chunk_guard SELECT count(*) FROM history_chunk_manifest;
    INSERT INTO tenrate_empty_chunk_guard SELECT count(*) FROM history_chunk_payload;
    INSERT INTO tenrate_empty_chunk_guard SELECT count(*) FROM snapshot_history WHERE storage_encoding=2;
    DROP TRIGGER history_chunk_deleted;
    DROP TRIGGER history_chunk_rewritten;
    DROP TRIGGER history_manifest_release;
    DROP TRIGGER history_manifest_index;
    DROP TRIGGER history_chunk_release;
    DROP TABLE history_chunk_reference;
    DROP TABLE history_chunk_manifest;
    DROP TABLE history_chunk_payload;
    DROP INDEX IF EXISTS snapshot_history_header_guard;
    DROP INDEX IF EXISTS snapshot_history_schema_v9;
    PRAGMA user_version=5;
    COMMIT;";

pub fn insert_history_sql(manifest: &str, rows: usize, first: usize, last: usize) -> String {
    // Record the source header and the first inserted row ID once, in the
    // same transaction as the first batch. Subsequent saves change current_snapshot.
    let source = if first == 1 {
        format!("CREATE TABLE fixture.seed AS SELECT schema_version,revision,item_count, \
            updated_at_epoch_millis, last_insert_rowid()-{last}+1 AS first_id \
            FROM current_snapshot WHERE workspace_key='guest';")
    } else {
        String::new()
    };
    format!("ATTACH DATABASE '{manifest}' AS fixture; BEGIN IMMEDIATE; \
         INSERT INTO snapshot_history (workspace_key, schema_version, revision, item_count, \
             app_data_json, sha256, envelope_sha256, created_at_epoch_millis) \
         SELECT c.workspace_key, c.schema_version, c.revision, c.item_count, \
             b.payload || e.suffix, e.digest, '', c.updated_at_epoch_millis - {rows} + e.n \
         FROM current_snapshot c CROSS JOIN fixture.base b CROSS JOIN fixture.entries e \
         WHERE c.workspace_key='guest' AND e.n BETWEEN {first} AND {last} ORDER BY e.n; {source} COMMIT;")
}

pub fn verify_history_sql(manifest: &str, rows: usize, payload_bytes: u64) -> String {
    format!("ATTACH DATABASE '{manifest}' AS fixture; \
         SELECT count(*) || ':' || count(DISTINCT e.n) FROM snapshot_history h \
         JOIN current_snapshot c ON c.workspace_key=h.workspace_key CROSS JOIN fixture.base b \
         JOIN fixture.entries e ON e.n=h.created_at_epoch_millis-c.updated_at_epoch_millis+{rows} \
         WHERE h.workspace_key='guest' AND h.envelope_sha256='' AND h.sha256=e.digest \
         AND length(CAST(h.app_data_json AS BLOB))={payload_bytes} \
         AND CAST(h.app_data_json AS BLOB)=CAST(b.payload || e.suffix AS BLOB);")
}
