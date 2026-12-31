//! 3.0.3.149 - Hold a genuine editor request until a following edit is visible.
//! Only a new disposable GitHub guest, synthetic notes and a runner loopback responder.
use super::{android_functional_foreground, android_knowledge_move_acceptance, cmd, dump,
    ensure_emulator_root, exact_hex, fields, find, fs, header_keys, installed_digest,
    installed_version, read_fields, read_live_sqlite, sleep, start_session, stopped_sqlite,
    tap, tap_any, Duration, Instant, Path, PACKAGE};
use std::io::{BufRead,BufReader,Read,Write};
use std::net::{TcpListener,TcpStream};

const TITLE:&str="813045726";
const INPUT:&str="210653489";
const ACCEPTED:&str="492687310";
const TYPED:&str="492687310815";
const STALE:&str="373831469";

fn io(e:std::io::Error)->String{e.to_string()}

fn receive(listener:&TcpListener,expected:&str)->Result<TcpStream,String>{
    let deadline=Instant::now()+Duration::from_secs(20);
    let (stream,addr)=loop{
        match listener.accept(){
            Ok(s)=>break s,
            Err(e) if e.kind()==std::io::ErrorKind::WouldBlock && Instant::now()<deadline=>{
                sleep(Duration::from_millis(50));
            }
            Err(e)=>return Err(format!("No local request while waiting for a manual action: {e}")),
        }
    };
    if !addr.ip().is_loopback(){return Err("Not a local request".into());}
    stream.set_read_timeout(Some(Duration::from_secs(5))).map_err(io)?;
    let mut r=BufReader::new(stream);
    let mut request=String::new();
    r.read_line(&mut request).map_err(io)?;
    if request.trim()!="POST /v1/responses HTTP/1.1" {return Err("Wrong endpoint".into());}
    let mut length=0;
    for _ in 0..40{
        let mut line=String::new();
        r.read_line(&mut line).map_err(io)?;
        if line.trim().is_empty(){break;}
        if let Some(n)=line.to_ascii_lowercase().strip_prefix("content-length:"){
            length=n.trim().parse::<usize>().map_err(|_|"Bad body length")?;
        }
    }
    if !(1..=16384).contains(&length){return Err("Unexpected size".into());}
    let mut b=vec![0u8;length];
    r.read_exact(&mut b).map_err(io)?;
    let content=String::from_utf8(b).map_err(|_|"Invalid request encoding")?;
    if !content.contains(TITLE) || !content.contains(expected) || !content.contains("fixture-local")
       || content.contains(STALE) || content.contains(TYPED){return Err("Wrong synthetic draft at request time".into());}
    Ok(r.into_inner())
}
fn respond(mut s:TcpStream,value:&str)->Result<(),String>{
    let body=r#"{"status":"completed","error":null,"incomplete_details":null,"output":[{"type":"message","role":"assistant","status":"completed","content":[{"type":"output_text","text":"VALUE"}]}]}"#.replace("VALUE",value);
    write!(s,"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",body.len(),body).map_err(io)?;
    s.flush().map_err(io)?;
    s.shutdown(std::net::Shutdown::Write).map_err(io)
}
fn wait_idle()->Result<(),String>{
    let deadline=Instant::now()+Duration::from_secs(22);
    while dump()?.contains("模型正在整理"){
        if Instant::now()>deadline{return Err("Editor still waiting for the local reply".into());}
        sleep(Duration::from_millis(200));
    }
    Ok(())
}
fn assert_editor(root:&Path,stage:&str,expected:&str)->Result<(),String>{
    if read_fields(root,stage)?!=(TITLE.to_owned(),expected.to_owned()){
        return Err(format!("{stage}: wrong editor data"));
    }
    Ok(())
}
fn two_spaces(root:&Path,listener:&TcpListener)->Result<String,String>{
    cmd(&["shell","input","keyboard","keyevent","KEYCODE_SPACE"])?;
    sleep(Duration::from_secs(2));
    assert_editor(root,"first_space",&format!("{INPUT} "))?;
    cmd(&["shell","input","keyboard","keyevent","KEYCODE_SPACE"])?;
    let _=read_fields(root,"second_space")?;
    sleep(Duration::from_secs(4));
    let automatic=match listener.take_error().map_err(io)? {
        Some(_)=>return Err("Local responder unavailable".into()),
        None=>dump()?.contains("模型正在整理"),
    };
    if automatic {
        let pending=receive(listener,INPUT)?;
        respond(pending,STALE)?;
        wait_idle()?;
        assert_editor(root,"unsolicited",STALE)?;
        let receipt="automatic=1\nmanual=0\ncompleted=1\n";
        fs::write(root.join("space_requests.txt"),receipt).map_err(io)?;
        println!("{receipt}");
        return Err("Typing two ordinary spaces sent the draft without a toolbar action".into());
    }
    assert_editor(root,"no_action",&format!("{INPUT}  "))?;
    match listener.accept(){Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>{},_=>return Err("Request before manual action".into())}
    header_keys("815")?;
    let body=format!("{INPUT}  815");
    assert_editor(root,"authored",&body)?;
    if !tap_any(&["AI"])?{return Err("No manual button after two spaces".into());}
    let positive=receive(listener,&body)?;
    if !dump()?.contains("模型正在整理"){return Err("Missing manual busy state".into());}
    respond(positive,ACCEPTED)?;
    wait_idle()?;
    assert_editor(root,"manual_result",ACCEPTED)?;
    match listener.accept(){Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>{},_=>return Err("Duplicate manual request".into())}
    let receipt="automatic=0\nmanual=1\ncompleted=1\n";
    fs::write(root.join("space_requests.txt"),receipt).map_err(io)?;
    println!("{receipt}");
    Ok("The two authored spaces sent nothing. Only the toolbar sent the precise draft to the test responder.".into())
}
fn exercise(root:&Path,listener:&TcpListener,device_port:u16)->Result<String,String>{
    // A migrated, local-only configuration lets this test use the real JNI response
    // path. Refuse existing settings or data. Never read or change real credentials.
    let provision=r#"set -e
cd /data/user/0/com.ofairyo.gridtimer
test ! -L files
test ! -e databases
owner=$(stat -c %u .)
test "$owner" -ge 10000
if ! test -d files; then mkdir files; chown "$owner:$owner" files; chmod 700 files; fi
cd files
test -z "$(ls -A)"
umask 077
set -C
printf '%s\n' '{"aiApiKey":"fixture-only","aiBaseUrl":"http://127.0.0.1:PORT/v1","aiModel":"fixture-local"}' > sync_account.json
chown "$owner:$owner" sync_account.json
restorecon . sync_account.json
"#.replace("PORT",&device_port.to_string());
    cmd(&["shell",&provision])?;
    android_functional_foreground::await_home(root)?;
    cmd(&["shell","pm","grant",PACKAGE,"android.permission.POST_NOTIFICATIONS"])?;
    start_session()?;
    cmd(&["shell","cd /data/user/0/com.ofairyo.gridtimer/files && test ! -e sync_account.json && test -s sync_account.secure"])?;
    if !tap_any(&["新建","New"])?{return Err("No new note control".into());}
    tap(&fields()?[0])?;
    header_keys(TITLE)?;
    tap(&fields()?[1])?;
    header_keys(INPUT)?;
    assert_editor(root,"input",INPUT)?;
    if std::env::var("CASE").as_deref()==Ok("spaces_configured"){return two_spaces(root,listener);}
    if !tap_any(&["AI"])?{return Err("No manual rewrite action".into());}
    let first=receive(listener,INPUT)?;
    if !dump()?.contains("模型正在整理"){return Err("Missing first busy state".into());}
    #[cfg(verify_unicode)]
    if std::env::var("CASE").as_deref()==Ok("unicode") {
        respond(first,UNICODE_CLIP)?;
        wait_idle()?;
        return unicode_trial(root,listener);
    }
    respond(first,ACCEPTED)?;
    wait_idle()?;
    assert_editor(root,"accepted",ACCEPTED)?;
    if !tap_any(&["AI"])?{return Err("Cannot request another manual rewrite".into());}
    let second=receive(listener,ACCEPTED)?;
    let start=Instant::now();
    if !dump()?.contains("模型正在整理"){return Err("Missing second busy state".into());}
    cmd(&["shell","input","keyboard","keyevent","KEYCODE_MOVE_END"])?;
    header_keys("815")?;
    assert_editor(root,"while_pending",TYPED)?;
    if !dump()?.contains("模型正在整理"){return Err("Reply was not pending throughout edit".into());}
    let ms=start.elapsed().as_millis();
    respond(second,STALE)?;
    wait_idle()?;
    let seen=read_fields(root,"returned")?;
    if seen.0!=TITLE || ![TYPED,STALE].contains(&seen.1.as_str()){return Err("Unexpected return state".into());}
    if !tap_any(&["完成","Done"])? {return Err("Cannot save".into());}
    let query=format!("SELECT hex(json_extract(n.value,'$.document.blocks[0].text')) FROM current_snapshot s,json_each(s.app_data_json,'$.notes') n WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{TITLE}';");
    let stored=exact_hex(&seen.1);
    let start=Instant::now();
    loop {
        if dump()?.contains("最近便签") && read_live_sqlite(&query)?.trim()==stored {break;}
        if start.elapsed()>Duration::from_secs(20){return Err("No durable note receipt".into());}
    }
    cmd(&["shell","am","force-stop",PACKAGE])?;
    if stopped_sqlite(&query)?!=stored{return Err("Stopped editor differs".into());}
    start_session()?;
    tap(&find(&["最近便签"])?.ok_or("No recent note")?)?;
    assert_editor(root,"reopened",&seen.1)?;
    match listener.accept(){Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>{},_=>return Err("Unexpected third request".into())}
    let receipt=format!("requests=2\nfirst_accepted={ACCEPTED}\nwhile_pending={TYPED}\nheld_ms={ms}\nsecond_returned={STALE}\nafter={}\nSQLite={stored}\n",seen.1);
    fs::write(root.join("rewrite.txt"),&receipt).map_err(io)?;
    println!("{receipt}");
    if seen.1!=TYPED{return Err("Delayed successful reply overwrote the following edit".into());}
    Ok("Manual reply applied. A later edit survived a delayed successful reply, SQLite commit and cold launch.".into())
}
pub(super) fn run(root:&Path)->Result<String,String>{
    android_knowledge_move_acceptance::require_hosted_fixture()?;
    let glyphs=cfg!(verify_unicode) && std::env::var("CASE").as_deref()==Ok("unicode");
    if !glyphs && !matches!(std::env::var("CASE").as_deref(),Ok("rewrite"|"spaces_configured")){return Err("Wrong isolated job".into());}
    installed_version(&cmd(&["shell","dumpsys","package",PACKAGE])?)?;
    ensure_emulator_root()?;
    installed_digest(&std::env::var("APK_SHA256").map_err(|e|e.to_string())?)?;
    let local=TcpListener::bind(("127.0.0.1",0)).map_err(io)?;
    local.set_nonblocking(true).map_err(io)?;
    let host=format!("tcp:{}",local.local_addr().map_err(io)?.port());
    let device=cmd(&["reverse","--no-rebind","tcp:0",&host])?.trim().parse::<u16>().map_err(|_|"No temporary local port")?;
    let result=exercise(root,&local,device);
    let cleanup=cmd(&["reverse","--remove",&format!("tcp:{device}")]);
    cleanup?;
    result
}

#[cfg(verify_unicode)]
include!("android_unicode_edit.rs");
