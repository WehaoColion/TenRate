// 3.0.3.149 - Additional negative controls in one disposable hosted guest.
// Inject only after the unmodified .148 sweep and both full oracle readbacks.
// The original full-row upgrade and release stress scenarios run separately.
fn isolation(root: &Path, high: usize, prior: usize, stamp: &str) -> Result<String, String> {
    android_knowledge_move_acceptance::require_hosted_fixture()?;
    require_stopped_app()?;
    if std::env::var("GITHUB_ACTIONS").as_deref() != Ok("true") ||
        std::env::var("ISOLATION_FIXTURE").as_deref() != Ok("1") ||
        high < ROWS || device_manifest_sha256()? != stamp {
        return Err("Require the dedicated disposable signed upgrade".into());
    }
    let low = high - ROWS + 1;
    let picked = stopped_sqlite(&format!("SELECT id FROM snapshot_history
        WHERE id BETWEEN {low} AND {high} AND workspace_key='guest' AND storage_encoding=0
        AND typeof(app_data_json)='text' AND length(sha256)=64 AND envelope_sha256=''
        ORDER BY id LIMIT 8 OFFSET 32;"))?;
    let ids = picked.lines().map(amount).collect::<Result<Vec<_>, _>>()?;
    if ids.len() != 8 || !ids.windows(2).all(|w| w[0] < w[1]) || ids[0] < low ||
        ids[7] >= high - 128 || amount(&stopped_sqlite(PROGRESS)?)? < high {
        return Err("Missing raw rows in previously skipped prefix".into());
    }
    let names = ["digest_mismatch", "malformed_digest", "absent_digest", "short_envelope",
        "mismatched_envelope", "invalid_utf8", "binary_payload", "inactive_owner"];
    let edits = [
        "sha256=lower(hex(zeroblob(32)))",
        "sha256='z'||substr(sha256,2)",
        "sha256=''",
        "envelope_sha256=substr(sha256,1,63)",
        "envelope_sha256=lower(hex(zeroblob(32)))",
        "app_data_json=CAST(CAST(app_data_json AS BLOB)||x'C0AF' AS TEXT)",
        "app_data_json=CAST(app_data_json AS BLOB)",
        "workspace_key='inactive-test-workspace'",
    ];
    let mut sql = "BEGIN IMMEDIATE;".to_string();
    for (id, edit) in ids.iter().zip(edits) {
        sql.push_str(&format!("UPDATE snapshot_history SET {edit}
            WHERE id={id} AND workspace_key='guest' AND storage_encoding=0;
            SELECT changes();"));
    }
    sql.push_str("COMMIT;");
    let quoted = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    let write = format!("sqlite3 -batch -bail -cmd '.timeout 8000' {} {}", quoted(DATABASE), quoted(&sql));
    require_stopped_app()?;
    let changed = cmd_for(&["shell", &write], FULL_SCAN)?;
    require_stopped_app()?;
    if changed.trim().lines().collect::<Vec<_>>() != vec!["1"; 8] {
        return Err("Did not stage exactly eight independent controls".into());
    }
    let list = ids.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
    let read = format!("SELECT id,workspace_key,schema_version,revision,item_count,
        created_at_epoch_millis,storage_encoding,typeof(app_data_json),sha256,
        envelope_sha256,hex(app_data_json) FROM snapshot_history WHERE id IN ({list}) ORDER BY id;");
    let original = stopped_sqlite(&read)?;
    let rows = original.lines().map(|line|line.split('|').collect::<Vec<_>>()).collect::<Vec<_>>();
    if rows.len()!=8 || rows.iter().enumerate().any(|(i, r)| r.len()!=11 ||
        r[0] != ids[i].to_string() || r[6]!="0" || r[10].len()<1000 ||
        r[1] != (if i==7 {"inactive-test-workspace"} else {"guest"}) ||
        r[7] != (if i==6 {"blob"} else {"text"})) ||
        rows[0][8]!="0".repeat(64) || !rows[1][8].starts_with('z') ||
        !rows[2][8].is_empty() || rows[3][9].len()!=63 ||
        rows[4][9]!="0".repeat(64) || !rows[5][10].ends_with("C0AF") {
        return Err("Invalid boundary controls".into());
    }
    let digest_bytes = |data: &[u8]| -> Result<String,String> {
        let file = root.join("synthetic-comparison.tmp");
        fs::write(&file, data).map_err(|e|e.to_string())?;
        let output=std::process::Command::new("sha256sum").arg(&file).output();
        fs::remove_file(&file).map_err(|e|e.to_string())?;
        let output=output.map_err(|e|e.to_string())?;
        let hex=String::from_utf8(output.stdout).map_err(|e|e.to_string())?
            .split_whitespace().next().unwrap_or("").to_string();
        if !output.status.success() || hex.len()!=64 || !hex.bytes().all(|x|x.is_ascii_hexdigit()) {
            return Err("Missing control digest".into());
        }
        Ok(hex)
    };
    let digest = |s: &str| digest_bytes(s.as_bytes());
    // Establish both expected values from the stopped, pre-launch source,
    // independently of the candidate or its Kotlin snapshot reader.
    let mut identities = Vec::new();
    for row in rows.iter().take(6) {
        if row[10].len()%2!=0 || !row[10].bytes().all(|v|v.is_ascii_hexdigit()) {
            return Err("Invalid control payload capture".into());
        }
        let bytes=(0..row[10].len()).step_by(2)
            .map(|i|u8::from_str_radix(&row[10][i..i+2],16).map_err(|e|e.to_string()))
            .collect::<Result<Vec<_>,_>>()?;
        let prefix=["gridtimer-snapshot-envelope-v1","snapshot_history",row[0],row[1],
            row[2],row[3],row[4],row[5]].join("\0")+"\0";
        let mut envelope=prefix.into_bytes();
        envelope.extend_from_slice(&bytes);
        identities.push(format!("{}|{}|{}",row[0],digest_bytes(&bytes)?,digest_bytes(&envelope)?));
    }
    let expected_identity=identities.join("\n");
    fs::write(root.join("raw_reference.txt"),&expected_identity).map_err(|e|e.to_string())?;
    let expected = ROWS - ids.len();
    let packed = format!("SELECT count(*) FROM snapshot_history WHERE workspace_key='guest'
        AND id BETWEEN {low} AND {high} AND id NOT IN ({list}) AND storage_encoding=1
        AND app_data_json GLOB '!gridtimer-history-v1:*' AND envelope_sha256='' AND length(sha256)=64;");
    let done = "SELECT count(*) FROM history_auto_pack WHERE owner_hash LIKE 'v5raw:wide1:%' AND after_id=-1;";
    let mut report=String::from("scenario,id\n");
    for (id,name) in ids.iter().zip(names) { report.push_str(&format!("{name},{id}\n")); }
    fs::write(root.join("boundary_controls.txt"),report).map_err(|e|e.to_string())?;
    let check = |stage: &str| -> Result<usize,String> {
        require_stopped_app()?;
        // Startup verifies the database before maintenance. Mismatched rows
        // must be in the quarantine table, with the exact original identity
        // and bytes. A moved row is neither a deletion nor a newly trusted row.
        let normal=stopped_sqlite(&read)?;
        let held=stopped_sqlite(&format!("SELECT CAST(source_row_id AS INTEGER),workspace_key,
            schema_version,revision,item_count,source_timestamp_epoch_millis,0,typeof(app_data_json),
            stored_sha256,stored_envelope_sha256,hex(app_data_json) FROM snapshot_quarantine
            WHERE source_table='snapshot_history' AND CAST(source_row_id AS INTEGER) IN ({list})
            ORDER BY CAST(source_row_id AS INTEGER);"))?;
        let reasons=stopped_sqlite(&format!("SELECT CAST(source_row_id AS INTEGER),reason,
            length(observed_sha256),length(observed_envelope_sha256) FROM snapshot_quarantine
            WHERE source_table='snapshot_history' AND CAST(source_row_id AS INTEGER) IN ({list})
            ORDER BY CAST(source_row_id AS INTEGER);"))?;
        let observed=stopped_sqlite(&format!("SELECT CAST(source_row_id AS INTEGER),
            observed_sha256,observed_envelope_sha256 FROM snapshot_quarantine
            WHERE source_table='snapshot_history' AND CAST(source_row_id AS INTEGER) IN ({list})
            ORDER BY CAST(source_row_id AS INTEGER);"))?;
        fs::write(root.join(format!("observed_{stage}.txt")),&observed).map_err(|e|e.to_string())?;
        let count=if stage=="seeded"{0}else{6};
        let mut audit=String::from("id,case,location,exact,metadata,type,original_bytes,actual_bytes,original_row_hash,actual_row_hash\n");
        let mut assembled=Vec::new();
        let mut failed=false;
        for (i,old) in original.lines().enumerate() {
            let id=format!("{}|",ids[i]);
            let live:Vec<_>=normal.lines().filter(|s|s.starts_with(&id)).collect();
            let stored:Vec<_>=held.lines().filter(|s|s.starts_with(&id)).collect();
            let place=match(live.len(),stored.len()){(1,0)=>"original",(0,1)=>"quarantine",_=>"missing_or_duplicated"};
            let row=live.first().or_else(||stored.first()).copied().unwrap_or("");
            let a=old.rsplit_once('|').ok_or("Missing original bytes")?;
            let b=row.rsplit_once('|').unwrap_or(("",""));
            let kind=row.split('|').nth(7).unwrap_or("missing");
            let exact=old==row;
            let metadata=a.0==b.0;
            let details=format!("{},{},{place},{exact},{metadata},{kind},{},{},{},{}\n",ids[i],names[i],
                a.1.len()/2,b.1.len()/2,digest(old)?,digest(row)?);
            audit.push_str(&details);
            if !exact || place!=if i<count {"quarantine"}else{"original"} {
                eprintln!("Changed control at {stage}: {details}");
                if !exact && i==5 {
                    eprintln!("Synthetic UTF-8 tail: prior={} now={}",&a.1[a.1.len().saturating_sub(16)..],&b.1[b.1.len().saturating_sub(16)..]);
                }
                failed=true;
            }
            assembled.push(row);
        }
        let got=assembled.join("\n");
        fs::write(root.join(format!("controls_{stage}.txt")),audit).map_err(|e|e.to_string())?;
        fs::write(root.join(format!("reasons_{stage}.txt")),&reasons).map_err(|e|e.to_string())?;
        let expected_reasons=ids.iter().take(count).enumerate().map(|(i,id)|{
            let reason=if i==3 || i==4 {"envelope_mismatch"}else{"sha256_mismatch"};
            format!("{id}|{reason}|64|64")
        }).collect::<Vec<_>>().join("\n");
        if reasons!=expected_reasons {eprintln!("Expected {expected_reasons:?} got {reasons:?}");failed=true;}
        let n = amount(&stopped_sqlite(&packed)?)?;
        if observed!=(if count==0 {""} else {expected_identity.as_str()}) {
            eprintln!("Observed digests do not bind the exact original rows at {stage}");
            failed=true;
        }
        if failed || got!=original || normal.lines().count()+count!=8 || held.lines().count()!=count ||
            amount(&stopped_sqlite("SELECT count(*) FROM snapshot_quarantine;")?)?!=count {
            return Err(format!("Boundary protection failed at {stage}"));
        }
        if stopped_sqlite("PRAGMA quick_check;")?!="ok" || device_manifest_sha256()?!=stamp ||
            amount(&stopped_sqlite(&format!("SELECT COUNT(*) FROM snapshot_history WHERE id BETWEEN {low} AND {high};"))?)?+count!=ROWS ||
            amount(&stopped_sqlite("SELECT COUNT(*) FROM current_snapshot WHERE workspace_key='guest';")?)?!=1 {
            return Err("Database or manifest changed unexpectedly".into());
        }
        let checkpoint=stopped_sqlite("SELECT max(after_id) FROM history_auto_pack WHERE owner_hash LIKE 'v5raw:wide1:%';")?;
        let receipt=format!("stage={stage}\nrows={ROWS}\nexact_controls=8\nquarantined={count}\npacked={n}\nquick_check=ok\nsha256={}\nv5={checkpoint}\n",digest(&got)?);
        println!("{receipt}");
        fs::write(root.join(format!("isolation_{stage}.txt")),receipt).map_err(|e|e.to_string())?;
        Ok(n)
    };
    if check("seeded")?!=prior {return Err("The seeded controls affected other rows".into());}
    open()?;
    observe(&packed,prior+256)?;
    stop()?;
    let mid=check("interrupted")?;
    if mid<=prior || mid>=expected {return Err("Need a partial automatic transaction".into());}
    open()?;
    observe(&packed,expected)?;
    observe(done,1)?;
    stop()?;
    if check("finished")?!=expected {return Err("Valid rows left behind".into());}
    open()?;
    sleep(Duration::from_secs(7));
    directory(root)?;
    if super::find(&[SEED])?.is_none(){return Err("The seed page is unavailable".into());}
    stop()?;
    if check("cold")?!=expected || amount(&stopped_sqlite(done)?)?!=1 {
        return Err("Backfill changed on next cold launch".into());
    }
    Ok(format!("PASS: 8 exact controls with 6 quarantined records, {prior} to {mid} to {expected} valid packed rows. Visible page and SQLite integrity after restart."))
}
