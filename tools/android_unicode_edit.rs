// 3.0.3.149 - A real clipboard with a two-unit scalar at a title limit.
// No auxiliary Android package. UI text can be filtered by the hierarchy
// dumper, so supplementary characters must also match the persisted UTF-8.
const UNICODE_CLIP: &str = "甲🙂乙尾";
fn select_all_unicode() -> Result<(),String>{
    cmd(&["shell","input","keycombination","KEYCODE_CTRL_LEFT","KEYCODE_A"])?;
    sleep(Duration::from_millis(950));
    Ok(())
}
fn copy_unicode_body() -> Result<(),String> {
    tap(&fields()?[1])?;
    select_all_unicode()?;
    super::key("KEYCODE_COPY")
}
fn unicode_receipt(root:&Path,stage:&str,query:&str,exact:&str) -> Result<(),String> {
    let start=Instant::now();
    loop {
        let current=read_live_sqlite(query)?;
        if current.trim()==exact { break; }
        if start.elapsed()>=Duration::from_secs(20) {
            fs::write(root.join(format!("{stage}_actual.txt")),current).map_err(io)?;
            super::capture(root,"unexpected_value");
            return Err(format!("No byte-exact live record at {stage}"));
        }
        sleep(Duration::from_millis(300));
    }
    fs::write(root.join(format!("{stage}_live.txt")),read_live_sqlite(query)?).map_err(io)?;
    Ok(())
}
fn unicode_trial(root:&Path,listener:&TcpListener) -> Result<String,String> {
    use super::{key,header_field,capture,visible_app_nodes};
    use super::super::{create_folder,directory,enabled_control,prove_directory,CONFIRM};
    let (heading,initial)=read_fields(root,"unicode_source")?;
    if heading!=TITLE || !initial.starts_with('甲') || !initial.ends_with("乙尾") {return Err("Unexpected clipboard source in the editor".into());}
    copy_unicode_body()?;
    tap(&fields()?[0])?;
    select_all_unicode()?;
    key("KEYCODE_PASTE")?;
    key("KEYCODE_MOVE_END")?;
    header_keys("7")?;
    let (title,body)=read_fields(root,"unicode_copied")?;
    if body!=initial || title!=format!("{initial}7") {return Err("Title differs from full clipboard source".into());}
    if !tap_any(&["完成","Done"])? { return Err("No Save".into()); }
    let q="SELECT hex(json_extract(n.value,'$.title'))||'|'||hex(json_extract(n.value,'$.document.blocks[0].text')) FROM current_snapshot s,json_each(s.app_data_json,'$.notes') n WHERE s.workspace_key='guest' AND hex(json_extract(n.value,'$.title')) LIKE 'E794B2%' AND length(json_extract(n.value,'$.title'))<20;";
    let original=format!("{}|{}",exact_hex(&format!("{UNICODE_CLIP}7")),exact_hex(UNICODE_CLIP));
    unicode_receipt(root,"note",q,&original)?;
    cmd(&["shell","am","force-stop",PACKAGE])?;
    let first=stopped_sqlite(q)?;
    fs::write(root.join("note_stopped.txt"),&first).map_err(io)?;
    if first!=original {return Err("Stopped note changed".into());}
    start_session()?;
    tap(&find(&["最近便签"])?.ok_or("Cannot reopen Unicode note")?)?;
    if read_fields(root,"unicode_reopened")?!=(title,body) {return Err("Reopened note projection changed".into());}
    copy_unicode_body()?;
    tap(&fields()?[0])?;
    if !tap_any(&["完成","Done"])? { return Err("Cannot close reopened note".into()); }
    super::sticky_home()?;
    directory(root)?;
    let name="62490713";
    create_folder(root,name)?;
    if !tap_any(&["管理"])? || !tap_any(&["重命名"])? {return Err("Cannot edit a real folder title".into());}
    let field=header_field(true)?;
    if field.label!=name {return Err("Wrong folder".into());}
    tap(&field)?;
    let mut final_title=String::new();
    let mut csv=String::from("remaining_utf16,seed_length,expected_utf8_hex,ui_utf8_hex\n");
    for room in 0usize..=3 {
        select_all_unicode()?;
        let seed="6025917438".repeat(12)[..120-room].to_owned();
        header_keys(&seed)?;
        if header_field(true)?.label!=seed {return Err(format!("Bad seed at {room}"));}
        capture(root,&format!("unicode_seed_{room}"));
        key("KEYCODE_MOVE_HOME")?;
        key("KEYCODE_PASTE")?;
        let after=header_field(true)?.label;
        capture(root,&format!("unicode_after_{room}"));
        let prefix=match room {0=>"",1|2=>"甲",_=>"甲🙂"};
        let exact=format!("{prefix}{seed}");
        csv.push_str(&format!("{room},{},{},{}\n",seed.len(),exact_hex(&exact),exact_hex(&after)));
        fs::write(root.join("limits.csv"),&csv).map_err(io)?;
        if (room<3 && after!=exact) || (room==3 && !(after.starts_with('甲') && after.ends_with(&seed))) {
            return Err(format!("Surrogate boundary or suffix changed at {room}"));
        }
        final_title=exact;
    }
    let nodes=visible_app_nodes(&dump()?);
    tap(enabled_control(&nodes,CONFIRM).ok_or("No enabled confirmation control")?)?;
    let start=Instant::now();
    while !prove_directory(&dump()?,None) {
        if start.elapsed()>Duration::from_secs(18) {capture(root,"directory_wait");return Err("Directory did not return".into());}
    }
    capture(root,"unicode_directory");
    let folder="SELECT hex(json_extract(n.value,'$.title')) FROM current_snapshot s,json_each(s.app_data_json,'$.notes') n WHERE s.workspace_key='guest' AND json_extract(n.value,'$.document.knowledge.properties.__tenrate_container_kind.value')='folder' AND length(json_extract(n.value,'$.title'))>=100;";
    let stored=exact_hex(&final_title);
    unicode_receipt(root,"folder",folder,&stored)?;
    cmd(&["shell","am","force-stop",PACKAGE])?;
    for stage in ["stopped","restarted"] {
        if stage=="restarted" {
            cmd(&["shell","am","start","-W","-n",super::ACTIVITY])?;
            sleep(Duration::from_secs(6));
            directory(root)?;
            capture(root,"unicode_after_restart");
            cmd(&["shell","am","force-stop",PACKAGE])?;
        }
        let f=stopped_sqlite(folder)?;
        let n=stopped_sqlite(q)?;
        fs::write(root.join(format!("end_{stage}.txt")),format!("{n}\n{f}\n")).map_err(io)?;
        if f!=stored || n!=original || stopped_sqlite("PRAGMA quick_check;")?!="ok" {return Err(format!("Durability mismatch at {stage}"));}
    }
    match listener.accept(){Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>{},_=>return Err("Unexpected second request".into())}
    installed_digest(&std::env::var("APK_SHA256").map_err(|e|e.to_string())?)?;
    Ok("Clipboard and four Chinese/emoji boundary cases verified. Exact title and body bytes verified after two restarts.".into())
}
