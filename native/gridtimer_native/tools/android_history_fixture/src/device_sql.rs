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
