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
