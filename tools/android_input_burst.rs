//! 3.0.3.149 - Hold payload and key count constant across separator boundaries.
use super::{command, durable, ensure_ime, evidence, field, start, words, Check, Path};
use std::fs;

pub(crate) fn measure(root: &Path, is_knowledge: bool) -> Check<String> {
    let title = if is_knowledge { "8093710452" } else { "8093710453" };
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
            command(&["shell", "input", "text", &padded.replace(' ', "%s")])?;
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
    if failed { Err(summary) } else { Ok(summary) }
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
                let codes=batch.bytes().map(|b| if b==b' ' {62}else{7+b-b'0'})
                    .map(|n|n.to_string()).collect::<Vec<_>>().join(" ");
                command(&["shell",&format!("input keyboard keyevent {codes}")])?;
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
