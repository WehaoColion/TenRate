//! 3.0.3.149 - Exact source text across editing, local commit and relaunch.
//! Only the hosted, disposable guest fixture is eligible. Never replay input.
use super::{
    android_functional_foreground, android_knowledge_move_acceptance, capture, cmd, dump,
    ensure_emulator_root, find, fs, installed_version, read_live_sqlite, sleep, sticky_home,
    stopped_sqlite, tap, tap_any, visible_app_nodes, Duration, Node, Path, ACTIVITY, PACKAGE,
};
use std::time::Instant;

const FIRST: &str = "7362918504";
const SECOND: &str = "8120374956";

fn fields() -> Result<Vec<Node>, String> {
    let start = Instant::now();
    loop {
        let mut edit: Vec<_> = visible_app_nodes(&dump()?)
            .into_iter()
            .filter(|n| n.enabled && n.class_name.ends_with("EditText"))
            .collect();
        edit.sort_by_key(|n| n.bounds[1]);
        if edit.len() == 2 {
            return Ok(edit);
        }
        if start.elapsed() > Duration::from_secs(18) {
            return Err(format!("Expected title and body, found {} fields", edit.len()));
        }
        sleep(Duration::from_millis(250));
    }
}

fn read_fields(dir: &Path, stage: &str) -> Result<(String, String), String> {
    let edit = fields()?;
    let decode = |n: &Node| {
        n.label.replace("&#10;", "\n").replace("&#xA;", "\n").replace("&#xa;", "\n")
    };
    let pair = (decode(&edit[0]), decode(&edit[1]));
    let detail = format!("{stage}: title={:?} body={:?}", pair.0, pair.1);
    println!("{detail}");
    fs::write(dir.join(format!("{stage}.txt")), detail).map_err(|e| e.to_string())?;
    capture(dir, stage);
    Ok(pair)
}

fn start_session() -> Result<(), String> {
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(6));
    sticky_home()
}

fn key(code: &str) -> Result<(), String> {
    cmd(&["shell", "input", "keyevent", code])?;
    sleep(Duration::from_millis(350));
    Ok(())
}

fn exact_hex(input: &str) -> String {
    input.as_bytes().iter().map(|b| format!("{b:02X}")).collect()
}

pub(super) fn installed_digest(expected: &str) -> Result<(), String> {
    let paths = cmd(&["shell", "pm", "path", PACKAGE])?;
    let base = paths.trim().strip_prefix("package:").ok_or("No APK for probe")?;
    if paths.lines().count() != 1 || !base.starts_with("/data/app/") || !base.ends_with("/base.apk") ||
        !base.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-_.=~+".contains(&b)) {
        return Err("Unexpected installed APK path".into());
    }
    let digest = cmd(&["shell", "sha256sum", base])?;
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit())
        || digest.split_whitespace().next() != Some(expected) {
        return Err("Installed APK hash differs from the signed file".into());
    }
    println!("Verified installed APK SHA256={expected}");
    Ok(())
}

pub(super) fn run(root: &Path, spaces: bool, upgrade: bool) -> Result<String, String> {
    android_knowledge_move_acceptance::require_hosted_fixture()?;
    let expected_digest = std::env::var("APK_SHA256").map_err(|e| e.to_string())?;
    let before = cmd(&["shell", "dumpsys", "package", PACKAGE])?;
    ensure_emulator_root()?;
    if upgrade {
        if !before.lines().any(|l| l.trim() == "versionName=3.0.3.148") ||
            !before.lines().any(|l| l.trim().starts_with("versionCode=30281 ")) {
            return Err("Upgrade fixture must start with the previous signed package".into());
        }
        installed_digest(&std::env::var("PRIOR_SHA256").map_err(|e| e.to_string())?)?;
    } else {
        installed_version(&before)?;
        installed_digest(&expected_digest)?;
    }
    android_functional_foreground::await_home(root)?;
    cmd(&["shell", "pm", "grant", PACKAGE, "android.permission.POST_NOTIFICATIONS"])?;
    start_session()?;
    if !tap_any(&["新建", "New"])? {
        return Err("Sticky create action missing".into());
    }
    let title = if spaces { "7235001415" } else { "" };
    if spaces {
        tap(&fields()?[0])?;
        cmd(&["shell", "input", "text", title])?;
    }
    tap(&fields()?[1])?;
    if !spaces {
        key("KEYCODE_ENTER")?;
    }
    cmd(&["shell", "input", "text", FIRST])?;
    sleep(Duration::from_millis(500));
    if spaces {
        key("KEYCODE_SPACE")?;
        // Beyond the keyboard's rapid double-space punctuation interval.
        sleep(Duration::from_secs(2));
        key("KEYCODE_SPACE")?;
    } else {
        key("KEYCODE_ENTER")?;
        key("KEYCODE_ENTER")?;
    }
    cmd(&["shell", "input", "text", SECOND])?;
    if !spaces {
        if upgrade {
            // The pinned previous editor can lose an immediate terminal Enter.
            // Check the precondition once. Never repair text or replay the key.
            if read_fields(root, "00_prior_before_enter")? != (String::new(), format!("\n{FIRST}\n\n{SECOND}")) {
                return Err("Incorrect old sample before terminal Enter".into());
            }
        }
        key("KEYCODE_ENTER")?;
    }
    let body = if spaces {
        format!("{FIRST}  {SECOND}")
    } else {
        format!("\n{FIRST}\n\n{SECOND}\n")
    };
    let expected = (title.to_owned(), body.clone());
    let typed = read_fields(root, "01_entered")?;
    if !tap_any(&["完成", "Done"])? {
        return Err("Done control missing".into());
    }
    let started = Instant::now();
    loop {
        let view = dump()?;
        if view.contains("最近便签") && view.contains("回收站") {
            break;
        }
        if started.elapsed() > Duration::from_secs(12) {
            return Err("Editor did not return to collection".into());
        }
    }
    capture(root, "02_collection");
    let query = format!(
        "SELECT hex(coalesce(json_extract(n.value,'$.title'),''))||':'||\
         hex(json_extract(n.value,'$.document.blocks[0].text')) \
         FROM current_snapshot s,json_each(s.app_data_json,'$.notes') n \
         WHERE s.workspace_key='guest' AND instr(n.value,'{SECOND}')>0;"
    );
    let stored = format!("{}:{}", exact_hex(title), exact_hex(&body));
    let live = read_live_sqlite(&query)?.trim().to_owned();
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    let durable = stopped_sqlite(&query)?;
    let receipt = format!("expected={stored}\nlive={live}\nstopped={durable}\n");
    println!("{receipt}");
    fs::write(root.join("source_receipt.txt"), receipt).map_err(|e| e.to_string())?;
    if upgrade {
        if typed != expected || live != stored || durable != stored {
            return Err("Upgrade did not start with an exact previous document".into());
        }
        let path = std::env::var("TARGET_APK").map_err(|e| e.to_string())?;
        let install = super::cmd_for(&["install", "-r", &path], Duration::from_secs(150))?;
        if !install.lines().any(|l| l.trim() == "Success") {
            return Err(format!("Overlay upgrade failed: {install}"));
        }
        installed_digest(&expected_digest)?;
        if stopped_sqlite(&query)? != stored {
            return Err("Overlay changed the old row before the first cold open".into());
        }
        println!("Previous package upgraded without clearing data. Exact stored note before launch.");
    }
    let version = installed_version(&cmd(&["shell", "dumpsys", "package", PACKAGE])?)?;
    start_session()?;
    let summary = find(&["最近便签"])?.ok_or("Missing recent summary")?;
    tap(&summary)?;
    let reopened = read_fields(root, "03_reopened")?;
    if typed != expected || live != stored || durable != stored || reopened != expected {
        return Err(format!(
            "Sticky round trip: expected={expected:?} typed={typed:?} live_exact={} stopped_exact={} reopened={reopened:?}",
            live == stored, durable == stored
        ));
    }
    if !spaces {
        let new_title = "7285130649";
        tap(&fields()?[0])?;
        cmd(&["shell", "input", "text", new_title])?;
        let updated = (new_title.to_string(), body.clone());
        if read_fields(root, "04_edited_title")? != updated || !tap_any(&["完成", "Done"])? {
            return Err("Title-only edit lost body or could not be saved".into());
        }
        let deadline = Instant::now() + Duration::from_secs(24);
        let exact = format!("{}:{}", exact_hex(new_title), exact_hex(&body));
        loop {
            let scene = dump()?;
            if scene.contains("最近便签") && scene.contains("回收站") && read_live_sqlite(&query)?.trim() == exact {
                break;
            }
            if Instant::now() > deadline {
                return Err("Title edit and unmodified body did not commit to the same row".into());
            }
        }
        cmd(&["shell", "am", "force-stop", PACKAGE])?;
        let persisted = stopped_sqlite(&query)?;
        fs::write(root.join("updated_receipt.txt"), format!("expected={exact}\nstopped={persisted}\n"))
            .map_err(|e| e.to_string())?;
        if persisted != exact { return Err("Stopped SQLite body differs after retitling".into()); }
        start_session()?;
        tap(&find(&["最近便签"])?.ok_or("Missing updated recent summary")?)?;
        if read_fields(root, "05_edited_cold_open")? != updated {
            return Err("Second cold launch differs after editing only the title".into());
        }
    }
    Ok(format!(
        "PASS: Android {version} preserved {} in both fields, SQLite before and after process death, and the reopened recent note. Previous signed installation upgraded={upgrade}.",
        if spaces { "two deliberate spaces" } else { "an empty title and all leading, internal and trailing lines" }
    ))
}

// Independent header probe. Treat a selected-range replacement as one edit.
// Compare the actual editor with the row on disk, including a rejected overflow.
fn header_field(folder: bool) -> Result<Node,String> {
    if !folder { return Ok(fields()?.remove(0)); }
    let xml=dump()?;
    let mut edits: Vec<_> = visible_app_nodes(&xml).into_iter().filter(|n|
        n.enabled && n.class_name.ends_with("EditText")).collect();
    if !xml.contains("重命名") || edits.len()!=1 {
        return Err("Expected one rename field inside the actual folder dialog".into());
    }
    Ok(edits.remove(0))
}

fn header_keys(digits: &str) -> Result<(),String> {
    if digits.is_empty() || digits.len()>120 || !digits.bytes().all(|d|d.is_ascii_digit()) {
        return Err("Invalid digit fixture".into());
    }
    let mut line="input keyboard keyevent".to_string();
    for d in digits.bytes() {line.push_str(&format!(" KEYCODE_{}",d as char));}
    cmd(&["shell",&line])?;
    Ok(())
}

// Seed the isolated clipboard through the same signed field. Prove that the
// two characters paste as a unit when space is available, then replace them.
fn prepare_overlap(root:&Path, get:impl Fn()->Result<String,String>)->Result<(),String>{
    let all=||->Result<(),String>{
        cmd(&["shell","input","keycombination","KEYCODE_CTRL_LEFT","KEYCODE_A"])?;
        sleep(Duration::from_millis(950));Ok(())
    };
    header_keys("68")?;
    if get()? != "68" {return Err("Bad clipboard source".into());}
    all()?;
    key("KEYCODE_COPY")?;
    key("KEYCODE_MOVE_END")?;
    key("KEYCODE_PASTE")?;
    capture(root,"clipboard_control");
    if get()? != "6868" {return Err("Missing clipboard round trip".into());}
    all()
}

pub(super) fn header(root:&Path, folder:bool) -> Result<String,String> {
    if !folder {
        match std::env::var("CASE").as_deref() {
            #[cfg(verify_data_archive)]
            Ok("archive" | "archive_media")=>return archive_integrity(root),
            Ok("select_title_old")=>return replacement_trials(root,true),
            Ok("select_title")=>return replacement_trials(root,false),
            _=>{}
        }
    }
    android_knowledge_move_acceptance::require_hosted_fixture()?;
    let version=installed_version(&cmd(&["shell","dumpsys","package",PACKAGE])?)?;
    ensure_emulator_root()?;
    installed_digest(&std::env::var("APK_SHA256").map_err(|e|e.to_string())?)?;
    android_functional_foreground::await_home(root)?;
    cmd(&["shell","pm","grant",PACKAGE,"android.permission.POST_NOTIFICATIONS"])?;
    let name="62490713";
    if folder {
        cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
        sleep(Duration::from_secs(6));
        super::directory(root)?;
        super::create_folder(root,name)?;
        if !tap_any(&["管理"])? || !tap_any(&["重命名"])? {return Err("Folder rename missing".into());}
    } else {
        start_session()?;
        if !tap_any(&["新建"])? {return Err("Sticky create missing".into());}
        tap(&fields()?[1])?;
        header_keys("1049632840")?;
        tap(&fields()?[0])?;
        header_keys(name)?;
    }
    let field=header_field(folder)?;
    if field.label!=name {return Err(format!("Unexpected initial title length {}",field.label.len()));}
    tap(&field)?;
    cmd(&["shell","input","keycombination","KEYCODE_CTRL_LEFT","KEYCODE_A"])?;
    let paste=folder && std::env::var("CASE").as_deref()==Ok("paste_folder");
    if paste {
        sleep(Duration::from_millis(950));
        prepare_overlap(root,||Ok(header_field(true)?.label))?;
    }
    let input=format!("{}987654321","6025917438".repeat(11));
    header_keys(&input)?;
    let initial=header_field(folder)?.label;
    capture(root,"header_replace");
    fs::write(root.join("header_initial.txt"),format!("expected={input}\nactual={initial}\n")).map_err(|e|e.to_string())?;
    if initial!=input {return Err(format!("Replacing selected title: expected {} digits, actual {}.", input.len(),initial.len()));}
    if folder {
        key("KEYCODE_MOVE_HOME")?;
    } else {
        // A sticky title may wrap. Move to the start of the full title.
        cmd(&["shell","input","keycombination","KEYCODE_CTRL_LEFT","KEYCODE_A"])?;
        sleep(Duration::from_millis(650));
        key("KEYCODE_DPAD_LEFT")?;
        capture(root,"header_at_start");
    }
    let full=if paste {
        key("KEYCODE_PASTE")?;
        format!("6{input}")
    } else {
        header_keys("4")?;
        format!("4{input}")
    };
    if !paste && header_field(folder)?.label!=full {return Err("Leading insertion did not preserve the suffix at 119".into());}
    capture(root,"header_full");
    if folder {
        if !paste {header_keys("5")?;}
    } else {
        // The sticky header has no 120-character truncation policy.
        cmd(&["shell","input","keyboard","keyevent","KEYCODE_DEL","KEYCODE_4"])?;
    }
    let actual=header_field(folder)?.label;
    capture(root,"header_edited");
    let query=if folder {
        "SELECT json_extract(n.value,'$.title') FROM current_snapshot s,json_each(s.app_data_json,'$.notes') n WHERE s.workspace_key='guest' AND json_extract(n.value,'$.document.knowledge.properties.__tenrate_container_kind.value')='folder' AND length(json_extract(n.value,'$.title'))>=100;"
    } else {
        "SELECT json_extract(n.value,'$.title') FROM current_snapshot s,json_each(s.app_data_json,'$.notes') n WHERE s.workspace_key='guest' AND json_extract(n.value,'$.document.blocks[0].text')='1049632840';"
    };
    if folder {
        let nodes=visible_app_nodes(&dump()?);
        let button=super::enabled_control(&nodes,super::CONFIRM).ok_or("No unique enabled folder confirmation")?;
        tap(button)?;
    } else if !tap_any(&["完成","Done"])? {
        return Err("Sticky done missing".into());
    }
    let start=Instant::now();
    loop {
        let xml=dump()?;
        let closed=if folder {super::prove_directory(&xml,Some(&actual))}
            else {xml.contains("最近便签") && xml.contains("回收站")};
        if closed && read_live_sqlite(query)?.trim()==actual {break;}
        if start.elapsed()>Duration::from_secs(18) {return Err("UI and committed title did not agree".into());}
    }
    cmd(&["shell","am","force-stop",PACKAGE])?;
    let stored=stopped_sqlite(query)?;
    let report=format!("expected={full}\neditor={actual}\nSQLite={stored}\n");
    fs::write(root.join("header_result.txt"),&report).map_err(|e|e.to_string())?;
    println!("{report}");
    if full!=actual || full!=stored {return Err("Original suffix lost while editing title".into());}
    if paste {return Ok(format!("{version} folder: clipped a two-character paste to one and verified the original 119 digits."));}
    Ok(format!("{version} {}: selected title replaced with 119 keys, leading insert and subsequent edit verified in UI and stopped SQLite.",if folder {"folder rename"}else{"sticky title"}))
}

// Reproduce the 32-unit boundary on a synthetic guest ledger. Do not retry any
// input, save only through the visible form and check the exact stored cents.
fn income_node(xml:&str,id:&str) -> Result<Node,String> {
    let rows=visible_app_nodes(xml).into_iter().filter(|n|n.enabled &&
        n.class_name.ends_with("EditText") && n.resource_id.rsplit('/').next()==Some(id))
        .collect::<Vec<_>>();
    if rows.len()!=1 {return Err(format!("Expected one {id}, found {}",rows.len()));}
    Ok(rows[0].clone())
}
fn empty_focus(root:&Path,id:&str) -> Result<(),String> {
    let field=income_node(&dump()?,id)?;
    if !field.label.is_empty(){return Err(format!("Unexpected content on {id}"));}
    tap(&field)?;
    let xml=dump()?;
    let ready=xml.split("<node ").skip(1).filter_map(|n|n.split_once('>').map(|v|v.0)).filter(|n|
        super::attr(n,"package")==PACKAGE && super::attr(n,"focused")=="true" &&
        super::attr(n,"resource-id").rsplit('/').next()==Some(id)).count();
    if ready!=1 || !income_node(&xml,id)?.label.is_empty() {return Err(format!("Focus not ready for {id}"));}
    fs::write(root.join(format!("focus_{id}.xml")),xml).map_err(|e|e.to_string())?;
    Ok(())
}

pub(super) fn ledger(root:&Path,limit:bool) -> Result<String,String> {
    android_knowledge_move_acceptance::require_hosted_fixture()?;
    let version=installed_version(&cmd(&["shell","dumpsys","package",PACKAGE])?)?;
    ensure_emulator_root()?;
    installed_digest(&std::env::var("APK_SHA256").map_err(|e|e.to_string())?)?;
    android_functional_foreground::await_home(root)?;
    cmd(&["shell","pm","grant",PACKAGE,"android.permission.POST_NOTIFICATIONS"])?;
    cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(6));
    if !tap_any(&["风控"])? || !tap_any(&["记收入"])? {return Err("Income form unavailable".into());}
    let source="finance_income_source";
    let amount="finance_income_amount";
    capture(root,"empty");
    empty_focus(root,source)?;
    let wanted=if limit {
        let initial="6025917438602591743860987654321";
        assert_eq!(initial.len(),31);
        let paste=std::env::var("CASE").as_deref()==Ok("paste_income");
        if paste {prepare_overlap(root,||Ok(income_node(&dump()?,source)?.label))?;}
        header_keys(initial)?;
        if income_node(&dump()?,source)?.label!=initial {return Err("31 digits missing before limit".into());}
        if paste {capture(root,"paste_seed");}
        key("KEYCODE_MOVE_HOME")?;
        if paste {
            key("KEYCODE_PASTE")?;
            format!("6{initial}")
        } else {
            header_keys("4")?;
            let full=format!("4{initial}");
            if income_node(&dump()?,source)?.label!=full {return Err("Leading insertion failed at 31".into());}
            capture(root,"full");
            header_keys("5")?;
            full
        }
    } else {
        cmd(&["shell","input","text","82731"])?;
        "82731".to_string()
    };
    let observed=income_node(&dump()?,source)?.label;
    if observed.is_empty() || !observed.bytes().all(|b|b.is_ascii_digit()) {return Err("Source is missing or invalid".into());}
    capture(root,"typed");
    empty_focus(root,amount)?;
    cmd(&["shell","input","text","12.34"])?;
    let xml=dump()?;
    if income_node(&xml,source)?.label!=observed || income_node(&xml,amount)?.label!="12.34" {
        return Err("Income changed while entering amount".into());
    }
    capture(root,"before_save");
    let controls=visible_app_nodes(&xml);
    let button=super::enabled_control(&controls,&["保存"]).ok_or("No unique enabled Save")?;
    tap(button)?;
    let query="SELECT json_extract(i.value,'$.name')||'|'||json_extract(i.value,'$.amountMinor') FROM current_snapshot s,json_each(s.app_data_json,'$.financeProfile.dailyLedgers') d,json_each(d.value,'$.incomes') i WHERE s.workspace_key='guest' AND coalesce(json_extract(i.value,'$.deletedAtEpochMillis'),0)=0 AND length(json_extract(i.value,'$.id'))>0 AND json_type(i.value,'$.amountMinor')='integer' AND json_extract(i.value,'$.amountMinor')>0;";
    let start=Instant::now();
    let expected_db=format!("{observed}|1234");
    loop {
        let live=read_live_sqlite(query)?;
        if live.trim()==expected_db {break;}
        if start.elapsed()>Duration::from_secs(15){return Err(format!("Live income mismatch: {live}"));}
        sleep(Duration::from_millis(200));
    }
    capture(root,"saved");
    cmd(&["shell","am","force-stop",PACKAGE])?;
    let stored=stopped_sqlite(query)?;
    cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
    sleep(Duration::from_secs(5));
    let amount_visible=|xml:&str| xml.replace([' ','\u{a0}'],"").contains("收入¥12.34·支出") ||
        xml.replace([' ','\u{a0}'],"").contains("收入￥12.34·支出");
    if !amount_visible(&dump()?) && !tap_any(&["风控"])? {return Err("No ledger after restart".into());}
    capture(root,"reopened");
    if !amount_visible(&dump()?) {return Err("Missing exact 12.34 after relaunch".into());}
    let report=format!("expected={wanted}\neditor={observed}\nSQLite={stored}\n");
    fs::write(root.join("income_result.txt"),&report).map_err(|e|e.to_string())?;
    println!("{report}");
    if wanted!=observed || stored!=expected_db {return Err("Income source lost original suffix or amount".into());}
    Ok(format!("{version} income: exact source and 1234 cents in stopped SQLite and 12.34 after restart."))
}

// Long notes scroll the title off screen while the keyboard is open.
// Check it before scrolling, after commit in SQLite and again after restart.
fn focused_lines(root:&Path,stage:&str) -> Result<String,String> {
    let xml=dump()?;
    fs::write(root.join(format!("{stage}.xml")),&xml).map_err(|e|e.to_string())?;
    let mut lines=xml.split("<node ").skip(1).filter_map(|n|n.split_once('>').map(|v|v.0)).filter(|n|
        super::attr(n,"class")=="android.widget.EditText" && super::attr(n,"package")==PACKAGE &&
        super::attr(n,"enabled")=="true" && super::attr(n,"focused")=="true");
    let body=super::attr(lines.next().ok_or("No focused sticky EditText")?,"text")
        .replace("&#10;", "\n").replace("&#xA;", "\n").replace("&#xa;", "\n");
    if lines.next().is_some() || body.split('\n').count()!=17 {
        return Err(format!("{stage}: expected a single focused 17-line note"));
    }
    fs::write(root.join(format!("{stage}.txt")),&body).map_err(|e|e.to_string())?;
    println!("{stage}: {body:?}");
    Ok(body)
}

// Move across short rows; verify the resulting insertion in the real sticky
// editor, the stopped database and the reopened field. No offsets are injected.
pub(super) fn line_movement(root: &Path) -> Result<String,String> {
    android_knowledge_move_acceptance::require_hosted_fixture()?;
    let version=installed_version(&cmd(&["shell","dumpsys","package",PACKAGE])?)?;
    ensure_emulator_root()?;
    installed_digest(&std::env::var("APK_SHA256").map_err(|e| e.to_string())?)?;
    android_functional_foreground::await_home(root)?;
    cmd(&["shell","pm","grant",PACKAGE,"android.permission.POST_NOTIFICATIONS"])?;
    start_session()?;
    if !tap_any(&["新建","New"])? { return Err("Cannot open sticky editor".into()); }
    let title="7235001491";
    tap(&fields()?[0])?;
    header_keys(title)?;
    if read_fields(root,"before_scroll")?.0!=title {return Err("Initial title mismatch".into());}
    tap(&fields()?[1])?;
    let mut lines=["84201735";17];
    lines[8]="84";
    lines[13]="8420";
    for (i,line) in lines.iter().enumerate() {
        if i>0 {key("KEYCODE_ENTER")?;}
        header_keys(line)?;
        sleep(Duration::from_millis(450));
    }
    let initial=lines.join("\n");
    if focused_lines(root,"created")?!=initial {return Err("Initial hard lines incorrect".into());}
    cmd(&["shell",&format!("input keyboard keyevent{}"," KEYCODE_DPAD_UP".repeat(10))])?;
    if focused_lines(root,"up_ten")?!=initial {return Err("Up changed the authored text".into());}
    cmd(&["shell",&format!("input keyboard keyevent{}"," KEYCODE_DPAD_DOWN".repeat(4))])?;
    if focused_lines(root,"down_four")?!=initial {return Err("Down changed the authored text".into());}
    header_keys("997")?;
    lines[10]="84201735997";
    let expected=(title.to_owned(),lines.join("\n"));
    let typed=focused_lines(root,"marked")?;
    if typed.matches("997").count()!=1 {return Err("Marker missing or duplicated".into());}
    if !tap_any(&["完成","Done"])? {return Err("No Done button".into());}
    let query=format!("SELECT hex(json_extract(n.value,'$.document.blocks[0].text')) FROM current_snapshot s,json_each(s.app_data_json,'$.notes') n WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{title}';");
    let start=Instant::now();
    let actual_hex=exact_hex(&typed);
    loop {
        if dump()?.contains("最近便签") && read_live_sqlite(&query)?.trim()==actual_hex {break;}
        if start.elapsed()>Duration::from_secs(16) {return Err("No exact live sticky receipt".into());}
    }
    cmd(&["shell","am","force-stop",PACKAGE])?;
    if stopped_sqlite(&query)?!=actual_hex {return Err("Stopped sticky body differs".into());}
    start_session()?;
    tap(&find(&["最近便签"])?.ok_or("Missing newest sticky note")?)?;
    if read_fields(root,"reopened")?!=(title.to_owned(),typed.clone()) {return Err("Relaunch changed sticky body".into());}
    let position=typed.find("997").unwrap();
    let row=typed[..position].split('\n').count();
    let column=typed[..position].rsplit('\n').next().unwrap().len();
    let receipt=format!("expected_row=11\nexpected_offset=8\nactual_row={row}\nactual_offset={column}\nSQLite={actual_hex}\n");
    fs::write(root.join("sticky_lines.txt"),&receipt).map_err(|e|e.to_string())?;
    println!("{receipt}");
    if typed!=expected.1 {return Err(format!("Insertion after ten Up and four Down landed at line {row}, offset {column}; wanted line 11, offset 8"));}
    Ok(format!("{version} 17 sticky lines: 10 Up and 4 Down crossed short rows and inserted once at line 11, offset 8. Verified on disk and after restart."))
}

#[path="android_rewrite_race.rs"]
mod rewrite_race;
pub(super) fn rewrite(root:&Path)->Result<String,String>{
    rewrite_race::run(root)
}

// Separate diagnostic. Alternating order keeps the slow and rapid cases on
// the same installed app, IME and emulator. Each result is recorded once.
fn replacement_trials(root:&Path, old:bool) -> Result<String,String> {
    android_knowledge_move_acceptance::require_hosted_fixture()?;
    ensure_emulator_root()?;
    let env=|name:&str| std::env::var(name).map_err(|e|e.to_string());
    let sha=if old {env("PRIOR_SHA256")?} else {env("APK_SHA256")?};
    installed_digest(&sha)?;
    let info=cmd(&["shell","dumpsys","package",PACKAGE])?;
    if old {
        if !info.lines().any(|l|l.trim()=="versionName=3.0.3.148") {return Err("Wrong prior version".into());}
    } else {installed_version(&info)?;}
    android_functional_foreground::await_home(root)?;
    cmd(&["shell","pm","grant",PACKAGE,"android.permission.POST_NOTIFICATIONS"])?;
    start_session()?;
    if !tap_any(&["新建"])? {return Err("Sticky create missing".into());}
    tap(&fields()?[1])?;
    header_keys("1049632840")?;
    tap(&fields()?[0])?;
    let write=|s:&str|fs::write(root.join("title_trials.csv"),s).map_err(|e|e.to_string());
    let mut csv="round,mode,seed,expected,actual,body,ctrl_ms,typing_ms,exact\n".to_owned();
    let mut failed=0usize;
    let mut modes=Vec::new();
    for _ in 0..9 {
        modes.extend(["immediate","settled","keyboard","keyboard","settled","immediate"]);
    }
    for (round,mode) in modes.into_iter().enumerate() {
        let seed=format!("{}",62490713+round);
        if round>0 {
            cmd(&["shell","input","keycombination","KEYCODE_CTRL_LEFT","KEYCODE_A"])?;
            sleep(Duration::from_millis(900));
        }
        header_keys(&seed)?;
        let before=fields()?;
        if before[0].label!=seed || before[1].label!="1049632840" {
            capture(root,&format!("setup_{round}"));
            return Err(format!("Round {round}: cannot prepare an exact title for a new independent trial"));
        }
        tap(&before[0])?;
        let start=Instant::now();
        if mode=="keyboard" {
            cmd(&["shell","input","keyboard","keycombination","KEYCODE_CTRL_LEFT","KEYCODE_A"])?;
        } else {
            cmd(&["shell","input","keycombination","KEYCODE_CTRL_LEFT","KEYCODE_A"])?;
        }
        let ctrl=start.elapsed().as_millis();
        if mode=="settled" {sleep(Duration::from_millis(650));}
        let input=format!("{}{}","6025917438".repeat(11),987654321-round);
        let start=Instant::now();
        header_keys(&input)?;
        let typing=start.elapsed().as_millis();
        let now=fields()?;
        let actual=&now[0].label;
        let body=&now[1].label;
        let exact=*actual==input && body=="1049632840";
        println!("Title selection: trial={round} mode={mode} actual={} expected={} ctrl_ms={ctrl} input_ms={typing} exact={exact}",actual.len(),input.len());
        csv.push_str(&format!("{round},{mode},{seed},{input},{actual},{body},{ctrl},{typing},{exact}\n"));
        write(&csv)?;
        if !exact {
            failed+=1;
            capture(root,&format!("failure_{round}"));
        }
    }
    installed_digest(&sha)?;
    if failed!=0 {return Err(format!("{failed} failed title replacements. Each retained in title_trials.csv."));}
    Ok("54 exact title replacements, original body retained across all conditions".into())
}

#[cfg(verify_data_archive)]
include!("android_archive_integrity.rs");
