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
    let digest = |data: &str| -> Result<String,String> {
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
        let got = stopped_sqlite(&read)?;
        let n = amount(&stopped_sqlite(&packed)?)?;
        if got != original {
            for (i, (old,new)) in original.lines().zip(got.lines()).enumerate() {
                if old!=new { eprintln!("Changed control: {} at {stage}",names[i]); }
            }
            return Err(format!("Boundary row changed at {stage}"));
        }
        if stopped_sqlite("PRAGMA quick_check;")?!="ok" || device_manifest_sha256()?!=stamp ||
            amount(&stopped_sqlite(&format!("SELECT COUNT(*) FROM snapshot_history WHERE id BETWEEN {low} AND {high};"))?)?!=ROWS ||
            amount(&stopped_sqlite("SELECT COUNT(*) FROM current_snapshot WHERE workspace_key='guest';")?)?!=1 {
            return Err("Database or manifest changed unexpectedly".into());
        }
        let checkpoint=stopped_sqlite("SELECT max(after_id) FROM history_auto_pack WHERE owner_hash LIKE 'v5raw:wide1:%';")?;
        let receipt=format!("stage={stage}\nrows={ROWS}\nuntouched=8\npacked={n}\nquick_check=ok\nsha256={}\nv5={checkpoint}\n",digest(&got)?);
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
    Ok(format!("PASS: 8 exact untouched controls, {prior} to {mid} to {expected} valid packed rows. Visible page and SQLite integrity after restart."))
}
