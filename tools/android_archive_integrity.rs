// 3.0.3.149 - Read back the real export before and after two synthetic
// quarantine records. Only a disposable guest on a hosted test AVD qualifies.
// The cache ZIP and database never enter the uploaded evidence folder.
const ARCH_CONTROLS: [[&str;4];2] = [["799001","7B22736368656D6156657273696F6E223A31352C226E6F746573223A5B5D2C226D61726B6572223A22E58E9FE69687EFBFBD227D","f8fc39a63c0f6b558e6e9aedeafb705eb6fc06163f67c038b69b95b0d8efe373","76422a1fd2037bd40c4da81aa4da55c1b683899d487ea42d69980c145c55c950"],["799002","7B22736368656D6156657273696F6E223A31352C226E6F746573223A5B5D2C226D61726B6572223A22E58E9FE69687EFBFBD227DC0AF","ac36f058abb6c9dc8c82ff05608e3ba508dd367af3fe313e1c7c529725d2f1d9","4b9e4616102161b6f01e0f2138c08bb5d66be0e82de2f8610aae62cbf363b8da"]];
const ARCH_CACHE: &str = "/data/user/0/com.ofairyo.gridtimer/cache/shared_exports";
const ARCH_SQL: &str = "SELECT source_row_id,hex(app_data_json),observed_sha256,observed_envelope_sha256
    FROM snapshot_quarantine WHERE workspace_key='guest' AND source_table='snapshot_history'
    AND source_row_id IN ('799001','799002') AND schema_version=15 AND revision=42
    AND item_count=1 AND source_timestamp_epoch_millis=99 AND reason='sha256_mismatch'
    AND typeof(app_data_json)='text' ORDER BY source_row_id;";

fn archive_list() -> Result<Vec<String>, String> {
    let output=cmd(&["shell",&format!("if test -d {ARCH_CACHE}; then cd {ARCH_CACHE} && for f in *.zip; do if test -f \"$f\"; then echo \"$f\"; fi; done; fi")])?;
    let mut names=Vec::new();
    for name in output.lines().map(str::trim).filter(|n|!n.is_empty()) {
        if !name.ends_with(".zip") || !name.contains("_data_") ||
            !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b)) {
            return Err("Unexpected export name in the fresh test workspace".into());
        }
        names.push(name.to_owned());
    }
    Ok(names)
}

fn media_variant()->bool {std::env::var("CASE").as_deref()==Ok("archive_media")}
const FIXTURE_DIGEST:&str="f245eb8bf5dba179364071bdc4a3af86d2ae1d561671ab1222226ed6c9e6a4a9";
const FIXTURE_NAMES:[&str;2]=["archive_copy_a.bin","archive_copy_b.bin"];

// First run a normal UI export on the clean guest. Add two byte-identical
// files only to that stopped guest. Reject existing paths and symlinks.
fn stage_guest_files(root:&Path)->Result<(),String>{
    super::require_stopped_app()?;
    let dir="/data/user/0/com.ofairyo.gridtimer/files";
    let path=format!("{dir}/note_media/guest");
    if stopped_sqlite("SELECT group_concat(workspace_key) FROM current_snapshot;")? != "guest" ||
        !media_variant() || !archive_list()?.iter().any(|n|n.ends_with(".zip")) {
        return Err("Expected the verified clean export before the media test".into());
    }
    let uid=cmd(&["shell","stat","-c","%u",dir])?.trim().parse::<u32>().map_err(|e|e.to_string())?;
    if !(10000..=19999).contains(&uid) {return Err("Unexpected data directory owner".into());}
    for d in [format!("{dir}/note_media"),path.clone()]{
        let setup=format!("set -e; test ! -L {d}; if test ! -d {d}; then mkdir {d}; chown {uid}:{uid} {d}; fi; test \"$(stat -c %u {d})\" = {uid}");
        cmd(&["shell",&setup])?;
    }
    let mut receipt=String::new();
    for name in FIXTURE_NAMES {
        super::require_stopped_app()?;
        let dest=format!("{path}/{name}");
        let create=format!("set -e; set -C; test ! -e {dest}; test ! -L {dest}; echo 'Z3Vlc3QAbWVkaWHwn5iA/4AK' | base64 -d > {dest}; chown {uid}:{uid} {dest}; sha256sum {dest}");
        let observed=cmd(&["shell",&create])?;
        if observed.split_whitespace().next()!=Some(FIXTURE_DIGEST){return Err("Synthetic file mismatch".into());}
        receipt.push_str(&format!("{name}\t{FIXTURE_DIGEST}\n"));
    }
    fs::write(root.join("guest_blobs.tsv"),receipt).map_err(|e|e.to_string())
}

fn archive_rows(count:usize) -> String {
    if media_variant() && count==1 {return ARCH_CONTROLS[1].join("|");}
    ARCH_CONTROLS[..count].iter().map(|r|r.join("|")).collect::<Vec<_>>().join("\n")
}

fn archive_seed(root:&Path,stage:usize) -> Result<(),String> {
    super::require_stopped_app()?;
    if stopped_sqlite("SELECT group_concat(workspace_key) FROM current_snapshot;")? != "guest"
        || stopped_sqlite(ARCH_SQL)?!=archive_rows(stage-1) ||
        stopped_sqlite("SELECT count(*) FROM snapshot_quarantine;")? != (stage-1).to_string() {
        return Err("Not an isolated synthetic guest or control set changed".into());
    }
    if stage==1 && media_variant(){stage_guest_files(root)?;}
    let sql=if stage==3 && media_variant() {
        "UPDATE snapshot_quarantine SET observed_envelope_sha256=lower(hex(zeroblob(32)))
        WHERE source_row_id='799002' AND workspace_key='guest' AND source_table='snapshot_history';".to_owned()
    } else if stage==3 {
        "UPDATE snapshot_quarantine SET observed_sha256=lower(hex(zeroblob(32)))
        WHERE source_row_id='799002' AND workspace_key='guest' AND source_table='snapshot_history';".to_owned()
    } else {
        let [id,hex,payload,envelope]=ARCH_CONTROLS[if media_variant(){2-stage}else{stage-1}];
        format!("INSERT INTO snapshot_quarantine (
            source_table,source_row_id,workspace_key,schema_version,revision,item_count,
            app_data_json,stored_sha256,observed_sha256,stored_envelope_sha256,
            observed_envelope_sha256,reason,source_timestamp_epoch_millis,quarantined_at_epoch_millis)
            VALUES ('snapshot_history','{id}','guest',15,42,1,CAST(X'{hex}' AS TEXT),
            lower(hex(zeroblob(32))),'{payload}','','{envelope}','sha256_mismatch',99,100);")
    };
    let quoted=format!("'{}'",sql.replace('\'', "'\\''"));
    let mutation=format!("sqlite3 -batch -bail {} {quoted}",super::DATABASE);
    super::require_stopped_app()?;
    cmd(&["shell",&mutation])?;
    super::require_stopped_app()?;
    let expected=if stage==3 {archive_rows(2).replace(ARCH_CONTROLS[1][if media_variant(){3}else{2}],&"0".repeat(64))}else{archive_rows(stage)};
    if stopped_sqlite(ARCH_SQL)?!=expected || stopped_sqlite("PRAGMA quick_check;")?!="ok" {
        return Err("Control insertion verification failed".into());
    }
    Ok(())
}

fn archive_click(root:&Path,stage:usize) -> Result<(),String> {
    cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(6));
    super::wait_for_workspace_restore()?;
    let mut moved=false;
    for round in 0..24 {
        let xml=dump()?;
        let nodes=visible_app_nodes(&xml);
        if nodes.is_empty() {
            if moved || round>=3 {break;}
            sleep(Duration::from_secs(1));
            continue;
        }
        if let Some(button)=nodes.iter().find(|node|node.enabled &&
            (node.resource_id=="diagnostics_export_data" || node.label=="导出数据" || node.label=="Export data")) {
            fs::write(root.join(format!("action_{stage}.xml")),&xml).map_err(|e|e.to_string())?;
            tap(button)?;
            return Ok(());
        }
        if !moved && !xml.contains("focus_timer_start") && !xml.contains("slot_tile_") {
            if let Some(tab)=nodes.iter().find(|node|node.label=="计时" || node.label=="Timer") {
                tap(tab)?;
                moved=true;
                continue;
            }
        }
        moved=true;
        super::swipe()?;
    }
    capture(root,"missing_export");
    Err("No enabled diagnostic data export action".into())
}

fn archive_readback(root:&Path,stage:usize,name:&str)->Result<String,String> {
    use std::process::Command;
    let temp=std::path::PathBuf::from(std::env::var("RUNNER_TEMP").map_err(|e|e.to_string())?);
    let local=temp.join(format!("isolated-archive-{stage}.zip"));
    let db=temp.join(format!("isolated-archive-{stage}.db"));
    let remote=format!("/data/local/tmp/tenrate-archive-readback-{stage}.db");
    let local_name=local.to_str().ok_or("Invalid runner path")?;
    let db_name=db.to_str().ok_or("Invalid runner path")?;
    if local.exists() || db.exists(){return Err("Archive result already exists".into());}
    cmd(&["shell",&format!("test ! -e {remote}")])?;
    let result=(||{
        cmd(&["pull",&format!("{ARCH_CACHE}/{name}"),local_name])?;
        let file=Command::new("sha256sum").arg(local_name).output().map_err(|e|e.to_string())?;
        let sum=String::from_utf8_lossy(&file.stdout).split_whitespace().next().unwrap_or("").to_string();
        let origin=cmd(&["shell","sha256sum",&format!("{ARCH_CACHE}/{name}")])?;
        if !file.status.success() || sum.len()!=64 || origin.split_whitespace().next()!=Some(sum.as_str()) {
            return Err("ZIP hash mismatch".to_owned());
        }
        let extract=|args:&[&str]|->Result<Vec<u8>,String>{
            let data=Command::new("unzip").args(args).output().map_err(|e|e.to_string())?;
            if !data.status.success() || !data.stderr.is_empty(){return Err("Invalid export archive".into());}
            Ok(data.stdout)
        };
        extract(&["-tqq",local_name])?;
        let index=String::from_utf8(extract(&["-Z1",local_name])?).map_err(|e|e.to_string())?;
        for key in ["database/app_state.db","app_data.json"] {
            if index.lines().filter(|entry|*entry==key).count()!=1 {return Err("Missing or duplicate ZIP item".into());}
        }
        if media_variant(){
            let blob=format!("note_media/blobs/{FIXTURE_DIGEST}");
            let catalog="note_media/manifest.tsv";
            if index.lines().filter(|s| *s==catalog).count()!=1 {return Err("Bad attachment index".into());}
            let list=String::from_utf8(extract(&["-p",local_name,catalog])?).map_err(|e|e.to_string())?;
            let matches=index.lines().filter(|n|*n==blob).count();
            if stage==0 {
                if matches!=0 || FIXTURE_NAMES.iter().any(|n|list.contains(n)) {return Err("Unexpected guest fixture before injection".into());}
            } else {
                let expected=b"guest\x00media\xf0\x9f\x98\x80\xff\x80\n";
                if matches!=1 || extract(&["-p",local_name,&blob])?.as_slice()!=expected {
                    return Err("Lost, duplicated or changed the original attachment payload".into());
                }
                let mut keep=String::new();
                for name in FIXTURE_NAMES {
                    let entries=list.lines().filter(|row|row.split('\t').nth(6)==Some(name)).collect::<Vec<_>>();
                    if entries.len()!=1 {return Err(format!("Expected one conservative reference to {name}"));}
                    let c=entries[0].split('\t').collect::<Vec<_>>();
                    if c.len()!=10 || c[0]!="guest" || c[1]!="conservative-workspace-copy" ||
                        c[7]!=blob || c[8]!="18" || c[9]!=FIXTURE_DIGEST {return Err("Bad attachment mapping".into());}
                    keep.push_str(entries[0]);
                    keep.push('\n');
                }
                fs::write(root.join(format!("media_{stage}.tsv")),keep).map_err(|e|e.to_string())?;
                println!("stage {stage}: two guest references and one original 18-byte attachment blob");
            }
        }
        let payload=extract(&["-p",local_name,"database/app_state.db"])?;
        let current=extract(&["-p",local_name,"app_data.json"])?;
        if current.is_empty() || !payload.starts_with(b"SQLite format 3\0"){return Err("Missing workspace".into());}
        fs::write(&db,&payload).map_err(|e|e.to_string())?;
        cmd(&["push",db_name,&remote])?;
        let query=|sql:&str|cmd(&["shell",&format!("sqlite3 -readonly -batch -bail {remote} '{}'",sql.replace('\'',"'\\''"))]);
        let got=query(ARCH_SQL)?;
        let json_hex=current.iter().map(|n|format!("{n:02X}")).collect::<String>();
        if got.trim()!=archive_rows(stage) || query("PRAGMA quick_check;")?.trim()!="ok" ||
            query("SELECT count(*) FROM snapshot_quarantine;")?.trim()!=stage.to_string() ||
            query("SELECT hex(app_data_json) FROM current_snapshot WHERE workspace_key='guest';")?.trim()!=json_hex {
            return Err("Export lost a byte, metadata, digest, row, or active workspace identity".into());
        }
        fs::write(root.join(format!("exported_{stage}.txt")),got.trim()).map_err(|e|e.to_string())?;
        Ok(format!("{stage},verified,{sum},{},{},{},ok",payload.len(),current.len(),stage))
    })();
    if local.exists(){fs::remove_file(&local).map_err(|e|e.to_string())?;}
    if db.exists(){fs::remove_file(&db).map_err(|e|e.to_string())?;}
    cmd(&["shell",&format!("if test -f {remote}; then rm {remote}; fi")])?;
    result
}

fn archive_integrity(root:&Path) -> Result<String,String> {
    android_knowledge_move_acceptance::require_hosted_fixture()?;
    if !matches!(std::env::var("CASE").as_deref(),Ok("archive" | "archive_media")) {return Err("Dedicated guest required".into());}
    ensure_emulator_root()?;
    let sha=std::env::var("APK_SHA256").map_err(|e|e.to_string())?;
    installed_digest(&sha)?;
    installed_version(&cmd(&["shell","dumpsys","package",PACKAGE])?)?;
    android_functional_foreground::await_home(root)?;
    cmd(&["shell","pm","grant",PACKAGE,"android.permission.POST_NOTIFICATIONS"])?;
    if !archive_list()?.is_empty(){return Err("Expected a clean export cache".into());}
    let mut report="stage,result,zip_sha256,db_size,current_size,quarantine,integrity\n".to_owned();
    for stage in 0..=3 {
        if stage>0 {archive_seed(root,stage)?;}
        let before=archive_list()?;
        archive_click(root,stage)?;
        let start=Instant::now();
        let mut moved=false;
        let line=loop {
            let after=archive_list()?;
            let new=after.iter().filter(|n|!before.contains(n)).collect::<Vec<_>>();
            let xml=dump()?;
            if new.len()==1 && stage<3 {
                fs::write(root.join(format!("result_{stage}.xml")),&xml).map_err(|e|e.to_string())?;
                break archive_readback(root,stage,new[0])?;
            }
            if !new.is_empty() {return Err("Unexpected ZIP created".into());}
            if xml.contains("生成失败") || xml.contains("导出失败") || xml.contains("快照摘要不匹配") ||
                xml.contains("snapshot digest") || xml.contains("quarantined snapshot") {
                fs::write(root.join(format!("result_{stage}.xml")),&xml).map_err(|e|e.to_string())?;
                capture(root,&format!("rejected_{stage}"));
                if stage!=3 {return Err(format!("Verified input at stage {stage} could not be exported"));}
                let reason=if media_variant(){"quarantined envelope evidence"}else{"quarantined snapshot digest"};
                if !xml.contains(reason) {
                    return Err("Wrong rejection reason".into());
                }
                sleep(Duration::from_secs(2));
                if archive_list()?.iter().any(|n|!before.contains(n)){return Err("Invalid ZIP published".into());}
                let outcome=if media_variant(){"invalid_envelope"}else{"invalid_digest"};
                break format!("3,rejected,no_new_zip,0,0,2,{outcome}");
            }
            if start.elapsed()>Duration::from_secs(100){
                capture(root,"unobserved_export");
                return Err(format!("Missing export verdict at stage {stage}"));
            }
            if !moved && visible_app_nodes(&xml).iter().any(|n|n.resource_id=="diagnostics_export_data" || n.label=="导出数据") {
                moved=true;
                cmd(&["shell","input","swipe","510","1570","510","980","450"])?;
            }
            sleep(Duration::from_millis(600));
        };
        println!("{line}");
        report.push_str(&line);
        report.push('\n');
        fs::write(root.join("archive_readback.csv"),&report).map_err(|e|e.to_string())?;
        cmd(&["shell","am","force-stop",PACKAGE])?;
        super::require_stopped_app()?;
    }
    installed_digest(&sha)?;
    Ok("Three private ZIP exports verified after cold launch. Tampered evidence rejected with no new ZIP.".into())
}
