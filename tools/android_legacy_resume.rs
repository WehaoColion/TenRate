//! 3.0.3.149 - Upgrade a genuine earlier cursor and compare every row after process death.
//! This small additional scenario is independent of the 500k and 1M release gates.
use super::{android_knowledge_move_acceptance,android_sticky_integrity::installed_digest,
    cmd,cmd_for,create_page,device_manifest_sha256,directory,ensure_emulator_root,fs,
    installed_version,read_live_sqlite,require_stopped_app,seed_history_inner,sleep,
    stopped_sqlite,Duration,Path,ACTIVITY,DATABASE,DEVICE_MANIFEST,FULL_SCAN,PACKAGE,SEED};
use std::time::Instant;
const ROWS:usize=8192;
const PROGRESS:&str="SELECT max(after_id) FROM history_auto_pack WHERE owner_hash LIKE 'wide1:%';";
const PACKED:&str="SELECT COUNT(*) FROM snapshot_history WHERE workspace_key='guest' AND envelope_sha256='' AND sha256<>'' AND storage_encoding=1 AND app_data_json GLOB '!gridtimer-history-v1:*';";
const LAST:&str="SELECT MAX(id) FROM snapshot_history WHERE workspace_key='guest' AND envelope_sha256='' AND sha256<>'';";

fn stop()->Result<(),String>{
    cmd(&["shell","am","force-stop",PACKAGE])?;
    require_stopped_app()
}
fn amount(s:&str)->Result<usize,String>{s.trim().parse().map_err(|_|"Missing durable history value".into())}
fn prove(root:&Path,label:&str,stamp:&str)->Result<usize,String>{
    require_stopped_app()?;
    if device_manifest_sha256()?!=stamp{return Err("Independent original changed".into());}
    let actual=amount(&stopped_sqlite(PACKED)?)?;
    if actual>ROWS{return Err("Too many old rows".into());}
    let old=amount(&stopped_sqlite("SELECT COUNT(*) FROM snapshot_history WHERE workspace_key='guest' AND envelope_sha256='' AND sha256<>'';")?)?;
    if old!=ROWS{return Err("Original row count changed".into());}
    let bytes=amount(&fs::read_to_string(root.join("history_payload_bytes.txt")).map_err(|e|e.to_string())?)?;
    let observed=cmd_for(&["shell","/data/local/tmp/tenrate_history_readback","--verify-stopped",DATABASE,DEVICE_MANIFEST,&ROWS.to_string()],FULL_SCAN)?;
    require_stopped_app()?;
    let expected=format!("verified_rows={ROWS} plain={} packed={actual} payload_bytes={} quick_check=ok",ROWS-actual,bytes*ROWS);
    if observed.trim()!=expected{return Err(format!("Oracle rejected {label}: {}",observed.trim()));}
    let progress=stopped_sqlite(PROGRESS)?;
    let v5=stopped_sqlite("SELECT coalesce(max(after_id),-2) FROM history_auto_pack WHERE owner_hash LIKE 'v5raw:wide1:%';")?;
    let entry=format!("{expected}\nwide={progress}\nv5={v5}\n");
    println!("{label}: {entry}");
    fs::write(root.join(format!("{label}.txt")),entry).map_err(|e|e.to_string())?;
    Ok(actual)
}
fn open()->Result<(),String>{
    cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
    Ok(())
}
fn observe(query:&str,goal:usize)->Result<(),String>{
    let begin=Instant::now();
    let mut before=0;
    loop {
        let value=read_live_sqlite(query)?;
        let n=amount(&value)?;
        if n<before{return Err("Reversed history progress".into());}
        if n>=goal{return Ok(())}
        if begin.elapsed()>Duration::from_secs(210){return Err(format!("Did not reach {goal}, last={n}"));}
        before=n;
        sleep(Duration::from_millis(650));
    }
}
pub(super) fn run(root:&Path)->Result<String,String>{
    android_knowledge_move_acceptance::require_hosted_fixture()?;
    if std::env::var("CASE").as_deref()!=Ok("legacy_resume"){return Err("Wrong dedicated fixture".into());}
    let value=|k:&str|std::env::var(k).map_err(|e|e.to_string());
    ensure_emulator_root()?;
    installed_digest(&value("PRIOR_SHA256")?)?;
    cmd(&["shell","pm","grant",PACKAGE,"android.permission.POST_NOTIFICATIONS"])?;
    open()?;
    sleep(Duration::from_secs(7));
    directory(root)?;
    create_page(root,SEED,||Ok(()))?;
    super::HISTORY_TRANSPORT.store(true,std::sync::atomic::Ordering::Relaxed);
    fs::write(root.join("history_stages.log"),format!("previous cursor replay, rows={ROWS}\n")).map_err(|e|e.to_string())?;
    let stamp=seed_history_inner(root,ROWS)?;
    let high=amount(&stopped_sqlite(LAST)?)?;
    open()?;
    sleep(Duration::from_secs(7));
    directory(root)?;
    // The old app must have actually passed every original row. Never seed
    // a simulated cursor or modify the app's own maintenance checkpoint.
    let start=Instant::now();
    loop {
        let exists=read_live_sqlite("SELECT count(*) FROM sqlite_master WHERE type='table' AND name='history_auto_pack';")?;
        if exists.trim()=="1" && !read_live_sqlite(PROGRESS)?.trim().is_empty(){break;}
        if start.elapsed()>Duration::from_secs(40){return Err("No legacy automatic sweep".into());}
        sleep(Duration::from_secs(1));
    }
    observe(PROGRESS,high)?;
    stop()?;
    let prior=prove(root,"old",&stamp)?;
    if prior>=ROWS/4 || amount(&stopped_sqlite(PROGRESS)?)?<high{return Err("Previous version did not skip the raw prefix".into());}
    fs::write(root.join("high.txt"),high.to_string()).map_err(|e|e.to_string())?;
    let install=cmd_for(&["install","-r",&value("TARGET_APK")?],Duration::from_secs(150))?;
    if !install.lines().any(|l|l.trim()=="Success"){return Err("Upgrade did not install".into());}
    installed_digest(&value("APK_SHA256")?)?;
    installed_version(&cmd(&["shell","dumpsys","package",PACKAGE])?)?;
    if prove(root,"overlaid",&stamp)?!=prior{return Err("Upgrade changed original bytes before first launch".into());}
    #[cfg(verify_legacy_isolation)]
    if value("ISOLATION_FIXTURE")?=="1" {return isolation(root,high,prior,&stamp);}
    open()?;
    observe(PACKED,prior+128)?;
    stop()?;
    let mid=prove(root,"interrupted",&stamp)?;
    if mid<=prior || mid>=ROWS{return Err("Could not observe genuine partial completion".into());}
    open()?;
    observe(PACKED,ROWS)?;
    directory(root)?;
    if super::find(&[SEED])?.is_none(){return Err("Seed page no longer visible".into());}
    stop()?;
    if prove(root,"resumed",&stamp)?!=ROWS{return Err("Did not finish on restart".into());}
    if device_manifest_sha256()?!=stamp{return Err("Independent manifest changed".into());}
    Ok(format!("PASS: {prior} to {mid} to {ROWS} with the real prior sweep cursor. Exact history bytes and independent SQLite integrity after each stop."))
}

#[cfg(verify_legacy_isolation)]
include!("android_legacy_isolation.rs");
