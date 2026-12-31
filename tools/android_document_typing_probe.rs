// 3.0.3.149 - Verify the committed page title before typing and after restart.
// v3.0.2.56 - Use compile-time IME-safe markers for document body assertions.
// v3.0.2.45 - Require fresh, complete accessibility evidence.
// v3.0.2.37 - Current editor state owns composition, exact selection evidence, same-instant timer comparison.
// v3.0.2.31 - Capture exact editor state when heading or paragraph disappears.
//! GitHub Android emulator acceptance of stable text entry and knowledge share images.
use std::{env, fs, path::{Path, PathBuf}, process::{Command, Output}, thread::sleep, time::Duration};

const APP: &str = "com.ofairyo.gridtimer";
const ACTIVITY: &str = "com.ofairyo.gridtimer/.MainActivity";
mod android_save_probe_fixture;
use android_save_probe_fixture::{installed_version, SqliteWriter};
mod android_share_cache_listing;
mod android_knowledge_share_probe;
mod android_editor_viewport;
#[path = "android_ime_marker.rs"]
mod android_ime_marker;
use android_ime_marker::ImeStableMarker;

const GRIP: &str = "拖动调整块顺序，点击打开操作菜单";
const TITLE: &str = ImeStableMarker::new("7391804025006016").as_str();
const HEADING_TEXT: ImeStableMarker = ImeStableMarker::new("7391804025006017");
const PARAGRAPH_TEXT: ImeStableMarker = ImeStableMarker::new("7391804025006018");
const NO_JUMP_TEXT: ImeStableMarker = ImeStableMarker::new("7391804025006019");
const HOT_SAVE_TEXT: ImeStableMarker = ImeStableMarker::new("7391804025006020");
const EXIT_SAVE_TEXT: ImeStableMarker = ImeStableMarker::new("7391804025006021");

#[derive(Clone, Debug)]
struct Node {
    text: String,
    description: String,
    class: String,
    bounds: [i32;4],
}
fn adb(args: &[&str]) -> Result<Output,String> {
    Command::new("adb").args(args).output().map_err(|e| e.to_string())
}
fn command(args: &[&str]) -> Result<String,String> {
    let out = adb(args)?;
    if out.status.success() { return Ok(String::from_utf8_lossy(&out.stdout).into_owned()); }
    Err(format!("adb {args:?}: status={} stderr={} stdout_bytes={}",
        out.status, String::from_utf8_lossy(&out.stderr), out.stdout.len()))
}
fn attr(node: &str,key:&str)->String{
    let pat=format!("{key}=\"");
    node.find(&pat).and_then(|i| {
        let tail=&node[i+pat.len()..];
        tail.find('"').map(|end|tail[..end].to_owned())
    }).unwrap_or_default()
}
fn nodes(xml:&str)->Vec<Node>{
    xml.split("<node ").skip(1).filter_map(|record|{
        let head=record.split('>').next()?;
        let bounds:Vec<i32>=attr(head,"bounds")
            .split(|c:char|!c.is_ascii_digit()&&c!='-')
            .filter(|p|!p.is_empty()).filter_map(|p|p.parse().ok()).collect();
        if bounds.len()!=4{return None;}
        Some(Node{
            text:attr(head,"text"), description:attr(head,"content-desc"),
            class:attr(head,"class"),bounds:[bounds[0],bounds[1],bounds[2],bounds[3]]
        })
    }).collect()
}
mod android_fresh_hierarchy;
fn tree()->Result<String,String>{
    android_fresh_hierarchy::fresh_hierarchy(command, "/sdcard/typing_stability_test.xml", 5)
}
fn evidence(path:&Path, label:&str){
    if let Ok(xml)=tree(){let _=fs::write(path.join(format!("{label}.xml")),xml);}
    if let Ok(o)=adb(&["exec-out","screencap","-p"]){
        if o.status.success()&&o.stdout.starts_with(b"\x89PNG"){
            let _=fs::write(path.join(format!("{label}.png")),o.stdout);
        }
    }
}
fn center(n:&Node)->(i32,i32) {
    ((n.bounds[0]+n.bounds[2])/2,(n.bounds[1]+n.bounds[3])/2)
}
fn tap(n:&Node)->Result<(),String> {
    let (x,y)=center(n);
    command(&["shell","input","tap",&x.to_string(),&y.to_string()])?;
    sleep(Duration::from_millis(850));
    Ok(())
}
fn seek(labels:&[&str])->Result<Option<Node>,String> {
    let ns=nodes(&tree()?);
    for exact in [true,false]{
        for label in labels{
            if let Some(node)=ns.iter().find(|n|
                n.bounds[2]>n.bounds[0]&&n.bounds[3]>n.bounds[1]&&
                if exact{n.text==*label||n.description==*label}
                else{n.text.contains(label)||n.description.contains(label)}
            ){return Ok(Some(node.clone()));}
        }
    }
    Ok(None)
}
fn tap_label(labels:&[&str])->Result<bool,String>{
    if let Some(n)=seek(labels)?{tap(&n)?;Ok(true)}else{Ok(false)}
}
fn clear_overlay()->Result<(),String>{
    for _ in 0..5{
        let ui=tree()?;
        if ui.contains("Pixel Launcher isn't responding") || ui.contains("Pixel Launcher isn&#39;t responding"){
            if tap_label(&["Close app"])?{continue;}
        }
        if ui.contains("Allow tenfold to send you notifications?"){
            if tap_label(&["Allow"])?{continue;}
        }
        break;
    }
    Ok(())
}
fn knowledge(evidence_root:&Path)->Result<(),String>{
    for attempt in 0..9 {
        clear_overlay()?;
        let ui=tree()?;
        if ui.contains("知识目录") || ui.contains("新建页面") || ui.contains("新建文件夹") ||
            ui.contains("Directory") || ui.contains("New page") || ui.contains("Blank page"){
            return Ok(());
        }
        evidence(evidence_root,&format!("navigation_{attempt}"));
        let _=tap_label(&["知识目录","知识库","知识","Knowledge","Notes","目录"])?;
    }
    Err("Knowledge directory could not be reached".into())
}
fn add_page(root:&Path)->Result<(),String>{
    // On a fresh English emulator the knowledge home already exposes a
    // "Blank page" template. That creates a page without an intermediate
    // "New page" choice; do not accidentally create two pages.
    if tap_label(&["Blank page","空白页"])? {
        evidence(root,"page_created_from_blank_template");
        return Ok(());
    }
    if tap_label(&["New page","新建页面"])? {
        evidence(root,"page_created_from_new_action");
        return Ok(());
    }
    evidence(root,"page_creation_missing");
    Err("Neither the blank-page template nor new-page button was visible".into())
}
fn open_persisted_page(root:&Path)->Result<(),String>{
    // The document list is below multiple full-height knowledge dashboard cards.
    // UIAutomator lists only composed LazyColumn items. After a fresh launch,
    // the page row exists in storage but is outside the current viewport.
    for attempt in 0..9 {
        if let Some(node)=seek(&[TITLE])?{
            tap(&node)?;
            sleep(Duration::from_millis(850));
            if tree()?.contains(GRIP) {
                return Ok(());
            }
        }
        evidence(root,&format!("reopen_scroll_{attempt}"));
        command(&["shell","input","swipe","540","1860","540","670","580"])?;
        sleep(Duration::from_millis(900));
    }
    Err("Saved page was not accessible after scrolling the full knowledge list".into())
}
fn edit_fields()->Result<Vec<Node>,String>{
    let ui=tree()?;
    let mut fields:Vec<Node>=nodes(&ui).into_iter()
        .filter(|n|n.class.ends_with("EditText")&&n.bounds[2]-n.bounds[0]>80)
        .collect();
    fields.sort_by_key(|n|center(n).1);
    Ok(fields)
}
fn write_text(s:&str)->Result<(),String>{
    command(&["shell","input","text",s])?;
    sleep(Duration::from_millis(800));
    Ok(())
}
fn write_marker(marker: ImeStableMarker) -> Result<(), String> {
    write_text(marker.as_str())
}
fn seek_marker(marker: ImeStableMarker) -> Result<Option<Node>, String> {
    seek(&[marker.as_str()])
}
fn key(code:&str)->Result<(),String>{
    command(&["shell","input","keyevent",code])?;
    sleep(Duration::from_millis(750));
    Ok(())
}
fn grips()->Result<Vec<Node>,String>{
    let mut found:Vec<Node>=nodes(&tree()?).into_iter()
        .filter(|n|n.description.contains(GRIP)).collect();
    found.sort_by_key(|n|center(n).1);
    Ok(found)
}
// Start at 119. A successful leading insert proves that the caret is
// at the front. One more key must not silently evict the original suffix.
// Same signed editor, keyboard, and numeric prefix. Every transition and
// overflow is independently read back. No taps or key sequences are retried.
fn paste_title(out:&Path)->Result<String,String>{
    let current=|| edit_fields()?.into_iter().next().map(|n| n.text).ok_or("No active title".to_owned());
    let select=||->Result<(),String>{
        command(&["shell","input","keycombination","KEYCODE_CTRL_LEFT","KEYCODE_A"])?;
        sleep(Duration::from_millis(950));Ok(())
    };
    write_text("68")?;
    if current()? != "68" {return Err("Synthetic clipboard source missing".into());}
    select()?;
    key("KEYCODE_COPY")?;
    key("KEYCODE_MOVE_END")?;
    key("KEYCODE_PASTE")?;
    evidence(out,"clipboard_control");
    if current()? != "6868" {return Err("Could not confirm a complete paste of 68".into());}
    select()?;
    let seed=format!("{}987654321","6025917438".repeat(11));
    for part in seed.as_bytes().chunks(20){write_text(std::str::from_utf8(part).unwrap())?;}
    evidence(out,"paste_seed");
    if current()? != seed {return Err("119 character source did not reach editor".into());}
    key("KEYCODE_MOVE_HOME")?;
    key("KEYCODE_PASTE")?;
    let after=current()?;
    let expected=format!("6{seed}");
    evidence(out,"paste_after");
    if !tap_label(&["返回","Back"])? {return Err("Missing title Back".into());}
    let start=std::time::Instant::now();
    while tree()?.contains(GRIP) {
        if start.elapsed()>Duration::from_secs(8){return Err("Title save did not finish".into());}
    }
    command(&["shell","am","force-stop",APP])?;
    let db=android_save_probe_fixture::DATABASE;
    let sql=format!("sqlite3 -readonly -batch -bail {db} \"SELECT json_extract(n.value,'$.title') FROM current_snapshot s,json_each(s.app_data_json,'$.notes') n WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title') LIKE '6%';\"");
    let persisted=command(&["shell",&sql])?;
    let row=format!("clipboard=68\nseed={seed}\nexpected={expected}\neditor={after}\nsqlite={}\n",persisted.trim());
    fs::write(out.join("paste.txt"),&row).map_err(|e|e.to_string())?;
    println!("{row}");
    if after!=expected || persisted.trim()!=expected {
        return Err("Partial paste changed a pre-existing character in the title".into());
    }
    Ok("PASS: Preserved all 119 original digits and accepted exactly the first pasted character in the editor and SQLite.".into())
}

fn page_position(out:&Path)->Result<String,String>{
    if env::var("RUNNER_ENVIRONMENT").as_deref()!=Ok("github-hosted") ||
        !matches!(env::var("CASE").as_deref(),Ok("select_page" | "paste_page")) ||
        !env::var("ANDROID_SERIAL").unwrap_or_default().starts_with("emulator-") ||
        command(&["shell","getprop","ro.kernel.qemu"])?.trim()!="1" {
        return Err("An isolated hosted guest is required".into());
    }
    if env::var("CASE").as_deref()==Ok("paste_page"){return paste_title(out);}
    let cycles=match env::var("POSITION_CYCLES").as_deref() {
        Ok("3")=>3,
        Ok("9")=>9,
        _=>return Err("Unknown number of balanced trials".into()),
    };
    let get=||edit_fields()?.into_iter().next().map(|f|f.text).ok_or("Missing active title".to_string());
    let mut csv=String::from("trial,mode,seed,expected,current,overflow,exact\n");
    let mut issues=0usize;
    let mut modes=Vec::new();
    for _ in 0..cycles { modes.extend(["immediate","settled","keyboard","keyboard","settled","immediate"]); }
    for (i,mode) in modes.into_iter().enumerate(){
        let seed=format!("{}{}","6025917438".repeat(11),987654321-i);
        if i>0{
            command(&["shell","input","keycombination","KEYCODE_CTRL_LEFT","KEYCODE_A"])?;
            sleep(Duration::from_millis(900));
        }
        for part in seed.as_bytes().chunks(20){write_text(std::str::from_utf8(part).unwrap())?;}
        if get()?!=seed{evidence(out,"failed_setup");return Err(format!("Title fixture did not reach the editor in trial {i}"));}
        if mode=="keyboard"{
            command(&["shell","input","keyboard","keyevent","KEYCODE_MOVE_HOME"])?;
        }else{
            command(&["shell","input","keyevent","KEYCODE_MOVE_HOME"])?;
        }
        if mode=="settled"{sleep(Duration::from_millis(650));}
        write_text("4")?;
        let current=get()?;
        let expected=format!("4{seed}");
        write_text("5")?;
        let overflow=get()?;
        let exact=current==expected&&overflow==expected;
        csv.push_str(&format!("{i},{mode},{seed},{expected},{current},{overflow},{exact}\n"));
        fs::write(out.join("page_trials.csv"),&csv).map_err(|e|e.to_string())?;
        println!("Title position {i} source={mode} exact={exact} suffix_intact={}",overflow==current);
        if !exact{
            issues+=1;
            evidence(out,&format!("position_{i}"));
        }
    }
    if issues>0 {return Err(format!("{issues} Home or overflow failures"));}
    Ok(format!("{} exact immediate or delayed Home insertions and rejected excess characters.",cycles*6))
}

fn title_limit(out: &Path) -> Result<String, String> {
    let original = format!("{}987654321", "6025917438".repeat(11));
    for part in original.as_bytes().chunks(20) {
        write_text(std::str::from_utf8(part).unwrap())?;
    }
    let title = || {
        edit_fields()?.into_iter().next()
            .map(|field| field.text).ok_or_else(|| "Missing page title".to_owned())
    };
    if title()? != original {
        evidence(out, "title_fixture");
        return Err("119-character setup did not reach the editor".into());
    }
    command(&["shell", "input", "keyevent", "KEYCODE_MOVE_HOME"])?;
    write_text("4")?;
    let full = format!("4{original}");
    if title()? != full {
        evidence(out, "title_position");
        return Err("Leading insert at 119 did not preserve the suffix".into());
    }
    evidence(out, "title_full");
    write_text("5")?;
    let after = title()?;
    evidence(out, "title_after_insert");
    if !tap_label(&["返回", "Back"])? { return Err("Missing title Back".into()); }
    let start = std::time::Instant::now();
    while tree()?.contains(GRIP) {
        if start.elapsed() > Duration::from_secs(8) { return Err("Title save did not finish".into()); }
    }
    command(&["shell", "am", "force-stop", APP])?;
    let db = android_save_probe_fixture::DATABASE;
    let sql = format!("sqlite3 -readonly -batch -bail {db} \"SELECT json_extract(n.value,'$.title') FROM current_snapshot s,json_each(s.app_data_json,'$.notes') n WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title') LIKE '4%';\"");
    let persisted = command(&["shell", &sql])?;
    let receipt = format!("expected={full}\neditor={after}\nSQLite={}", persisted.trim());
    println!("{receipt}");
    fs::write(out.join("title_limit.txt"), &receipt).map_err(|e| e.to_string())?;
    if after != full || persisted.trim() != full {
        return Err("Inserting into a full title changed existing text".into());
    }
    Ok("PASS: Inserting at 119 succeeded. Overflow at 120 preserved the exact original suffix in the editor and SQLite after force-stop.".into())
}

fn run(out:&Path)->Result<String,String>{
    command(&["wait-for-device"])?;
    // This single-threaded probe sets the adb target before running the scenario.
    // All later commands (including read-only recovery and Back) stay on it.
    let serial_reply = command(&["get-serialno"])?;
    let serial = serial_reply.trim();
    if serial.is_empty() || serial == "unknown" || serial.bytes().any(|b| !b.is_ascii_graphic()) {
        return Err("Could not establish the unique adb target for this typing scenario".into());
    }
    env::set_var("ANDROID_SERIAL", serial);
    let info=command(&["shell","dumpsys","package",APP])?;
    installed_version(&info)?;
    command(&["root"])?;
    command(&["wait-for-device"])?;
    command(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(7));
    evidence(out,"01_app_launched");
    if let Some(mode @ ("--burst-knowledge" | "--burst-sticky" | "--audit-knowledge" | "--audit-sticky" | "--viewport" | "--nav")) = env::args().nth(2).as_deref() {
        if env::var("RUNNER_ENVIRONMENT").as_deref() != Ok("github-hosted")
            || !serial.starts_with("emulator-") || command(&["shell", "getprop", "ro.kernel.qemu"])?.trim() != "1" {
            return Err("Requires an isolated hosted emulator".into());
        }
        return if mode == "--nav" { android_editor_viewport::navigation(out) }
            else if mode == "--viewport" { android_editor_viewport::both(out) }
            else if mode.starts_with("--audit-") { android_editor_viewport::audit(out, mode == "--audit-knowledge") }
            else { android_editor_viewport::burst(out, mode == "--burst-knowledge") };
    }
    knowledge(out)?;
    add_page(out)?;
    let fields=edit_fields()?;
    if fields.is_empty(){return Err("Document editor did not show any editable fields".into());}
    tap(&fields[0])?;
    if env::args().nth(2).as_deref() == Some("--page-position") { return page_position(out); }
    if env::args().nth(2).as_deref() == Some("--title-limit") {
        return title_limit(out);
    }
    write_text(TITLE)?;
    let titled = edit_fields()?;
    if !titled.first().is_some_and(|field| field.text == TITLE) {
        evidence(out, "title_not_committed");
        return Err("The editor did not accept the exact title before body input".into());
    }
    let body=titled.into_iter().last()
        .ok_or("Document body EditText missing")?;
    tap(&body)?;
    let before=grips()?.len();
    if before!=1 {return Err(format!("Expected one initial empty paragraph, found {before} grips"));}
    evidence(out,"02_blank_body");

    if !tap_label(&["插入","Insert","＋"])? {
        return Err("Insert toolbar command not accessible".into());
    }
    evidence(out,"03_insert_dialog");
    if !tap_label(&["一级标题","Heading 1","H1 标题"])? {
        return Err("H1 insertion command not accessible".into());
    }
    sleep(Duration::from_millis(950));
    let after_heading=grips()?.len();
    if after_heading!=before {
        return Err(format!("H1 generated a phantom blank paragraph: before={before}, after={after_heading}"));
    }
    evidence(out,"04_one_heading_block");

    let field=edit_fields()?.into_iter().last().ok_or("H1 field missing")?;
    tap(&field)?;
    write_marker(HEADING_TEXT)?;
    if seek_marker(HEADING_TEXT)?.is_none(){
        evidence(out,"heading_not_visible");
        return Err("New heading text is not editable".into());
    }
    key("66")?; // ENTER: one new paragraph, never two.
    write_marker(PARAGRAPH_TEXT)?;
    sleep(Duration::from_millis(1000));
    let after_enter=grips()?.len();
    if after_enter!=2 {
        evidence(out,"wrong_enter_block_count");
        return Err(format!("H1 Enter must produce exactly two blocks, got {after_enter}"));
    }
    let first=match seek_marker(HEADING_TEXT)? {
        Some(node) => node,
        None => { evidence(out,"heading_lost_after_enter"); return Err("Heading lost after Enter".into()); }
    };
    let second=match seek_marker(PARAGRAPH_TEXT)? {
        Some(node) => node,
        None => { evidence(out,"paragraph_missing_after_enter"); return Err("Paragraph not accessible".into()); }
    };
    let before_y=(center(&first).1,center(&second).1);
    evidence(out,"05_editor_before_regular_typing");

    // Same-line typing must not move the surrounding paragraph stack.
    let writer = SqliteWriter::acquire()?;
    write_marker(NO_JUMP_TEXT)?;
    let pending = tree()?;
    writer.release()?;
    fs::write(out.join("receipt_while_locked.xml"), &pending).map_err(|e| e.to_string())?;
    let has_state = |xml: &str, state: &str| xml.split("<node ").any(|node|
        attr(node.split('>').next().unwrap_or(""), "resource-id").ends_with(state));
    if !has_state(&pending, "document_save_saving") || has_state(&pending, "document_save_local_saved") {
        return Err("The edited document did not show a pending receipt while SQLite was locked".into());
    }
    let mut committed = false;
    for _ in 0..12 {
        if has_state(&tree()?, "document_save_local_saved") { committed = true; break; }
        sleep(Duration::from_millis(250));
    }
    if !committed {
        // Evidence is collected after the existing observation deadline.
        if let Ok(trace) = command(&["logcat", "-d", "-s", "NoteSaveLatency:I", "SQLiteLog:W"]) {
            fs::write(out.join("contended_save_logcat.txt"), &trace).map_err(|e| e.to_string())?;
            for line in trace.lines().filter(|line| line.contains("database_begin_") || line.contains("locked")) {
                eprintln!("{line}");
            }
        }
        return Err("No durable receipt after SQLite writer release".into());
    }
    // Measure an actual unblocked body edit, not only a new page or a locked writer.
    // UIAutomator dumps have their own latency; the wall-clock budget includes that.
    let hot_start = std::time::Instant::now();
    command(&["shell","input","text",HOT_SAVE_TEXT.as_str()])?;
    let expected_body = format!("{}{}{}", PARAGRAPH_TEXT.as_str(), NO_JUMP_TEXT.as_str(), HOT_SAVE_TEXT.as_str());
    let mut hot_saved = false;
    while hot_start.elapsed() < Duration::from_secs(8) {
        let ui = tree()?;
        if ui.contains(&expected_body) &&
            has_state(&ui, "document_save_local_saved") {
            hot_saved = true;
            break;
        }
        sleep(Duration::from_millis(100));
    }
    let hot_ms = hot_start.elapsed().as_millis();
    fs::write(out.join("hot_body_save_ms.txt"), format!("{hot_ms}\n")).map_err(|e| e.to_string())?;
    if !hot_saved || hot_ms > 8_000 {
        evidence(out,"hot_body_save_timeout");
        return Err(format!("Uncontended body edit did not reach a local receipt within 8s: {hot_ms}ms"));
    }
    let first_after=seek_marker(HEADING_TEXT)?.ok_or("Heading lost during typing")?;
    let second_after=seek(&[expected_body.as_str()])?.ok_or("Typed text lost")?;
    let after_y=(center(&first_after).1,center(&second_after).1);
    if (after_y.0-before_y.0).abs()>28 || (after_y.1-before_y.1).abs()>28 {
        evidence(out,"unexpected_scroll_movement");
        return Err(format!("Single-line typing shifted the canvas: {before_y:?} to {after_y:?}"));
    }
    evidence(out,"06_editor_after_regular_typing");

    // Reproduce a final edit followed immediately by the visible toolbar Back.
    // Do not treat an inaccessible editor (the saving barrier) as a completed exit.
    let back = seek(&["返回","Back"])?.ok_or("Document back action missing")?;
    let (back_x, back_y) = center(&back);
    command(&["logcat","-c"])?;
    command(&["shell","input","text",EXIT_SAVE_TEXT.as_str()])?;
    let expected_body_after_exit = format!("{}{}", expected_body, EXIT_SAVE_TEXT.as_str());
    let exit_start = std::time::Instant::now();
    command(&["shell","input","tap",&back_x.to_string(),&back_y.to_string()])?;
    let mut exited = false;
    while exit_start.elapsed() < Duration::from_secs(8) {
        let ui = tree()?;
        // The home list is virtualized: the page row can be off screen.
        // Require positive knowledge-home controls, not the page title.
        let visible = nodes(&ui);
        let has_label = |labels: &[&str]| visible.iter().any(|n|
            n.bounds[2]>n.bounds[0] && n.bounds[3]>n.bounds[1] &&
            labels.iter().any(|label| n.text == *label || n.description == *label));
        if has_label(&["Knowledge", "知识"]) &&
            has_label(&["New page", "新建页面"]) &&
            has_label(&["Directory", "目录", "知识目录"]) &&
            !ui.contains(GRIP) && !ui.contains("正在保存") &&
            !has_state(&ui, "document_save_saving") &&
            !has_state(&ui, "document_save_local_saved") {
            exited = true;
            break;
        }
        sleep(Duration::from_millis(100));
    }
    let exit_ms = exit_start.elapsed().as_millis();
    fs::write(out.join("edit_exit_save_ms.txt"), format!("{exit_ms}\n")).map_err(|e| e.to_string())?;
    if !exited || exit_ms > 8_000 {
        evidence(out,"edit_exit_save_timeout");
        return Err(format!("Final edit followed by toolbar Back exceeded the exit budget: {exit_ms}ms"));
    }

    // Measure the app's durable receipt independently of UIAutomator polling.
    let trace = command(&["logcat","-d","-s","NoteSaveLatency:I"])?;
    fs::write(out.join("edit_exit_receipt_trace.txt"), &trace).map_err(|e| e.to_string())?;
    let marker = "phase=document_exit_receipt durationMs=";
    let receipts: Vec<u128> = trace.lines().filter_map(|line|
        line.split_once(marker)?.1.split_whitespace().next()?.parse().ok()).collect();
    if receipts.len() != 1 {
        return Err(format!("Expected exactly one app durable exit receipt, got {receipts:?}"));
    }
    let receipt_ms = receipts[0];
    fs::write(out.join("edit_exit_receipt_ms.txt"), format!("{receipt_ms}\n")).map_err(|e| e.to_string())?;
    if receipt_ms > 1_500 {
        return Err(format!("Actual app exit persistence exceeded 1500ms: {receipt_ms}ms"));
    }

    command(&["shell","am","force-stop",APP])?;
    command(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(6));
    knowledge(out)?;
    open_persisted_page(out)?;
    evidence(out,"07_reopened_saved_heading");
    if !edit_fields()?.first().is_some_and(|field| field.text == TITLE) {
        return Err("Saved title changed after process restart".into());
    }
    if seek_marker(HEADING_TEXT)?.is_none() || seek(&[expected_body_after_exit.as_str()])?.is_none() {
        return Err("Heading or paragraph disappeared after process restart".into());
    }
    if command(&["shell","pidof",APP])?.trim().is_empty() {
        return Err("App did not remain running after reopening the document".into());
    }
    let share_result = android_knowledge_share_probe::export_and_check(out)?;
    let viewport = android_editor_viewport::both(out)?;
    Ok(format!("PASS: H1 reused one block. Enter created one paragraph. Row centers before/after typing were {before_y:?} and {after_y:?}. SQLite contention held the visible receipt in Saving. Uncontended body edit reached a local receipt in {hot_ms} ms and final edit followed by Back exited in {exit_ms} ms (including UIAutomator), with app durable receipt in {receipt_ms} ms. The heading and full paragraph survived force-stop after local confirmation.\n\n{share_result}\n\n{viewport}"))
}
fn main(){
    let path=env::args_os().nth(1).map(PathBuf::from)
        .unwrap_or_else(||PathBuf::from("document_typing_evidence"));
    fs::create_dir_all(&path).expect("evidence directory");
    let result=run(&path);
    evidence(&path,"08_final");
    let report=match &result{
        Ok(success)=>format!("# Android document typing emulator acceptance\n\n{success}\n\nOverall: PASS\n"),
        Err(reason)=>format!("# Android document typing emulator acceptance\n\nFailure: {reason}\n\nOverall: FAILED / NOT VERIFIED\n"),
    };
    fs::write(path.join("report.md"),&report).expect("report");
    println!("{report}");
    if result.is_err(){std::process::exit(1);}
}
