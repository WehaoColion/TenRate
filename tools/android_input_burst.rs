//! 3.0.3.149 - Hold payload and key count constant across separator boundaries.
use super::{command, durable, ensure_ime, evidence, field, start, words, Check, Path};
use std::fs;

pub(crate) fn measure(root: &Path, is_knowledge: bool) -> Check<String> {
    let title = if is_knowledge { super::super::TITLE } else { "8093710453" };
    start(root, is_knowledge, title)?;
    let mut expected = if is_knowledge { "# ".to_owned() } else { String::new() };
    let prefix = if is_knowledge { "# 8314719" } else { "8314719" };
    let mut previous = expected.clone();
    let data = words();
    let mut summary = String::new();
    let mut failed = false;
    for (idx, label) in ["digits", "separator_first", "separator_last", "separator_inside"].into_iter().enumerate() {
        let mut segment = String::new();
        for group in data.split(' ').collect::<Vec<_>>().chunks_exact(12).take(6) {
            // Each invocation sends 96 keys, with no delay and no repeated input.
            let padded = match idx {
                0 => format!("{}384962180579", group.concat()),
                1 => format!(" {}", group.join(" ")),
                2 => format!("{} ", group.join(" ")),
                _ => format!("{}7", group.join(" ")),
            };
            if padded.len() != 96 { return Err("Broken burst fixture".into()); }
            super::send_fresh_keys(&padded)?;
            segment.push_str(&padded);
        }
        expected.push_str(&segment);
        ensure_ime()?;
        let (actual, _) = field(root, label, prefix)?;
        let intact = actual.strip_prefix(&previous) == Some(segment.as_str());
        let all = actual == expected;
        // Check whether the actual text made it to SQLite as well as comparing
        // with the independent expected bytes. A shortened save is a failure.
        let committed = durable(title, &actual).is_ok();
        let line = format!("{label} expected_group={} actual_delta={} exact_group={intact} exact_to_date={all} ui_equals_db={committed}\n",
            segment.len(), actual.len() as isize - previous.len() as isize);
        print!("{line}");
        summary.push_str(&line);
        failed |= !intact || !all || !committed;
        fs::write(root.join("burst.tsv"), &summary).map_err(|e| e.to_string())?;
        fs::write(root.join(format!("{label}.expected.txt")), &expected).map_err(|e|e.to_string())?;
        previous = actual;
    }
    evidence(root, "final_burst");
    if failed { return Err(summary); }
    // One uninterrupted edit of the tail, including two spaces and immediate backspace.
    // No text retry or direct data writes, even if the guest is under load.
    command(&["shell", "input", "keyboard", "keyevent", "KEYCODE_DEL", "KEYCODE_DEL",
        "KEYCODE_DEL", "KEYCODE_9", "KEYCODE_SPACE", "KEYCODE_SPACE", "KEYCODE_1",
        "KEYCODE_2", "KEYCODE_DEL", "KEYCODE_8"])?;
    expected.truncate(expected.len() - 3);
    expected.push_str("9  18");
    fs::write(root.join("tail.expected.txt"), &expected).map_err(|e|e.to_string())?;
    let (actual, _) = field(root, "tail", prefix)?;
    if actual != expected { return Err(format!("Mixed tail differs: {} vs {} bytes", actual.len(), expected.len())); }
    durable(title, &expected)?;
    command(&["shell", "am", "force-stop", super::APP])?;
    let ensure_stopped = || -> Check<()> {
        let result = super::adb(&["shell", "pidof", super::APP])?;
        if result.status.code() != Some(1) || !result.stdout.is_empty() || !result.stderr.is_empty() {
            return Err("Cannot confirm process death".into());
        }
        Ok(())
    };
    ensure_stopped()?;
    durable(title, &expected)?;
    ensure_stopped()?;
    command(&["shell", "am", "start", "-W", "-n", super::ACTIVITY])?;
    std::thread::sleep(std::time::Duration::from_secs(6));
    if is_knowledge {
        super::knowledge(root)?;
        super::super::open_persisted_page(root)?;
    } else {
        let mut ready = false;
        for _ in 0..8 {
            let tree = super::tree()?;
            if tree.contains("最近便签") && tree.contains("回收站") && tree.contains(title) {
                ready = true;
                break;
            }
            if !super::tap_label(&["便签", "Sticky notes", "Quick notes"])? {
                std::thread::sleep(std::time::Duration::from_millis(450));
            }
        }
        if !ready || !super::tap_label(&["最近便签"])? {
            return Err("Saved sticky missing after process restart".into());
        }
    }
    let mut found = false;
    for _ in 0..4 {
        let ui = super::tree()?;
        fs::write(root.join("reopened.xml"), &ui).map_err(|e| e.to_string())?;
        let fields: Vec<_> = ui.split("<node ").skip(1).filter_map(|part| {
            let h = part.split_once('>')?.0;
            if super::attr(h, "package") != super::APP ||
                super::attr(h, "class") != "android.widget.EditText" ||
                super::attr(h, "enabled") != "true" { return None; }
            Some(super::attr(h, "text"))
        }).collect();
        if fields.iter().filter(|v| v.as_str() == title).count() == 1 &&
            fields.iter().filter(|v| v.as_str() == expected).count() == 1 {
            found = true;
            break;
        }
    }
    evidence(root, "cold_edit");
    if !found { return Err("Exact original title or full mixed body absent after cold launch".into()); }
    durable(title, &expected)?;
    summary.push_str("Tail edits, repeated spaces, stopped SQLite and cold editor matched exactly.");
    Ok(summary)
}

pub(crate) fn audit(root: &Path, is_knowledge: bool) -> Check<String> {
    use std::{thread::sleep, time::{Duration, Instant}};
    let title = if is_knowledge { "8093710454" } else { "8093710455" };
    start(root, is_knowledge, title)?;
    let prefix = if is_knowledge { "# 8314719" } else { "8314719" };
    let data = words();
    let mut summary = String::new();
    let mut previous = if is_knowledge { "# ".to_owned() } else { String::new() };
    let mut exact = true;
    let mut sent_numbers = 0u32;
    for (label, fresh, spaced) in [
        ("digits_text", false, false), ("digits_keys", true, false),
        ("spaces_text", false, true), ("spaces_keys", true, true),
    ] {
        let mut expected=String::new();
        let mut milliseconds=Vec::new();
        for group in data.split(' ').collect::<Vec<_>>().chunks_exact(12).take(6) {
            let batch=if spaced {format!(" {}",group.join(" "))}
                else {format!("{}384962180579",group.concat())};
            if batch.len()!=96 {return Err("Broken dispatch fixture".into());}
            sent_numbers += batch.bytes().filter(u8::is_ascii_digit).count() as u32;
            let start=Instant::now();
            if fresh {
                super::send_fresh_keys(&batch)?;
            } else {
                command(&["shell","input","text",&batch.replace(' ', "%s")])?;
            }
            milliseconds.push(start.elapsed().as_millis());
            expected.push_str(&batch);
        }
        ensure_ime()?;
        let (actual,_)=field(root,label,prefix)?;
        let same=actual.strip_prefix(&previous)==Some(expected.as_str());
        let committed=durable(title,&actual).is_ok();
        let status=format!("{label} expected={} delta={} exact={same} ui_equals_db={committed} input_ms={milliseconds:?}\n",
            expected.len(),actual.len() as isize-previous.len() as isize);
        print!("{status}");
        summary.push_str(&status);
        fs::write(root.join("dispatch-timing.txt"),&summary).map_err(|e|e.to_string())?;
        let logs=command(&["logcat","-d","-s","InputDispatcher:V","InputManager:V","NativeInputManager:V"])?;
        let errors=logs.lines().filter(|l| {let v=l.to_ascii_lowercase();
            v.contains("stale")||v.contains("dropped")||v.contains("dropping")||v.contains("timed out")
        }).collect::<Vec<_>>();
        println!("Dispatch logs for {label}: {} cumulative drop/timeout lines",errors.len());
        fs::write(root.join(format!("{label}_delivery.txt")),errors.join("\n")).map_err(|e|e.to_string())?;
        exact &= same && committed;
        previous=actual;
    }
    if is_knowledge {
        for _ in 0..2 {
            command(&["shell","input","keyevent","KEYCODE_BACK"])?;
            sleep(Duration::from_millis(1500));
        }
        let stats=command(&["logcat","-d","-s","NoteSaveLatency:I"])?;
        let measured=stats.lines().filter(|l|l.contains("phase=document_exit_input_boundary"))
            .collect::<Vec<_>>().join("\n");
        let report=format!("digits_requested={sent_numbers} initial_text_digits=8 title_digits=10\n{measured}\n");
        print!("{report}");
        fs::write(root.join("activity-input-counts.txt"),&report).map_err(|e|e.to_string())?;
        if measured.is_empty(){return Err("No independent activity input counts".into());}
    }
    if exact {Ok(summary)} else {Err(summary)}
}

// 3.0.3.149 - The accessibility cursor is published by the real editor.
// Observe each selection without tapping the document, and never repeat
// a missed key. As with the full acceptance, assert the exact text too.
fn observed_cursor(root:&Path,label:&str,expected:&str)->Check<usize> {
    let (current,_) = field(root,label,"# 8314719")?;
    if current!=expected {return Err(format!("{label} modified text while moving"));}
    let xml=fs::read_to_string(root.join(format!("{label}.xml"))).map_err(|e|e.to_string())?;
    let records=xml.split("<node ").skip(1).filter_map(|node|{
        let head=node.split_once('>')?.0;
        let id=super::attr(head,"resource-id");
        if super::attr(head,"package")!=super::APP || super::attr(head,"focused")!="true" {return None;}
        let fields=id.split_once("document_body_cursor_")?.1.split('_').collect::<Vec<_>>();
        if fields.len()!=4 || fields[0]!=fields[1] || fields[2]!=current.len().to_string() || fields[3]!="committed" {
            return None;
        }
        fields[0].parse::<usize>().ok()
    }).collect::<Vec<_>>();
    if records.len()!=1 {return Err(format!("{label}: no unique committed caret: {records:?}"));}
    Ok(records[0])
}

pub(crate) fn navigation(root:&Path)->Check<String> {
    let title="8093710458";
    start(root,true,title)?;
    let mut expected="# ".to_owned();
    for group in words().split(' ').collect::<Vec<_>>().chunks_exact(12).take(10) {
        let batch=format!("{}{}",if expected=="# "{""} else {" "},group.join(" "));
        super::send_fresh_keys(&batch)?;
        expected.push_str(&batch);
    }
    durable(title,&expected)?;
    ensure_ime()?;
    let mut positions=vec![observed_cursor(root,"start",&expected)?];
    if positions[0]!=expected.len(){return Err("Navigation did not start at the end".into());}
    evidence(root,"ready");
    for i in 1..=16 {
        command(&["shell","input","keyboard","keyevent","KEYCODE_DPAD_UP"])?;
        let offset=observed_cursor(root,&format!("up_{i:02}"),&expected)?;
        positions.push(offset);
        if i%4==0 {evidence(root,&format!("position_{i}"));}
    }
    let mut summary=format!("Single upward positions: {positions:?}\n");
    print!("{summary}");
    let single_exact=positions.windows(2).all(|p|p[0]>p[1]);
    let mut ok=single_exact;
    let initial=*positions.last().unwrap();
    let mut forward=vec!["shell","input","keyboard","keyevent"];
    forward.extend(["KEYCODE_DPAD_DOWN";8]);
    command(&forward)?;
    let down=observed_cursor(root,"down_fast",&expected)?;
    let mut back=vec!["shell","input","keyboard","keyevent"];
    back.extend(["KEYCODE_DPAD_UP";8]);
    command(&back)?;
    let up=observed_cursor(root,"up_fast",&expected)?;
    let fast_exact=down==positions[8] && up==initial;
    ok &= fast_exact;
    summary.push_str(&format!("Eight Down and eight Up from {initial}: down={down} expected={}, up={up} expected={initial}, single_exact={single_exact}, fast_exact={fast_exact}.\n",positions[8]));
    ensure_ime()?;
    durable(title,&expected)?;
    fs::write(root.join("positions.txt"),&summary).map_err(|e|e.to_string())?;
    if ok {Ok(summary)}else{Err(summary)}
}
