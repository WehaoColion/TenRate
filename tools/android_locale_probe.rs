//! Signed app locale switching, with actual screen evidence for each language.
use std::{fs, path::Path, process::Command, thread::sleep, time::Duration};
mod android_fresh_hierarchy;
mod android_launcher_overlay;
mod android_locale_probe_text;
const PACKAGE: &str = "com.ofairyo.gridtimer";
const ACTIVITY: &str = "com.ofairyo.gridtimer/.MainActivity";
const CATALOG: &str = include_str!("../native/gridtimer_native/src/sourcegen/ui_locales/core_navigation.tsv");
const LANGUAGES: [&str; 10] = ["en-US","hi-IN","es-ES","ar","fr-FR","bn-BD","pt-BR","id-ID","ur-PK","ja-JP"];
fn cmd(args: &[&str]) -> Result<String,String> {
    let output = Command::new("adb").args(args).output().map_err(|e|e.to_string())?;
    if !output.status.success() { return Err(format!("adb {args:?}: {}", String::from_utf8_lossy(&output.stderr))); }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

// Android 15/16 can print "Remote Exception" or "Unknown package" and still
// return zero from set-app-locales. Keep Android state separate from UI proof.
fn locale_matches(output: &str, user: u32, locale: &str) -> bool {
    let matches = |tag: &str| {
        output.trim() == format!("Locales for {PACKAGE} for user {user} are [{tag}]")
    };
    matches(locale) || (locale == "id-ID" && matches("in-ID"))
}

fn verify_locale(root: &Path, user: u32, locale: &str, phase: &str) -> Result<(), String> {
    let response = cmd(&["shell", "cmd", "locale", "get-app-locales", PACKAGE])?;
    fs::write(root.join(format!("{locale}.{phase}.txt")), &response).map_err(|e| e.to_string())?;
    if !locale_matches(&response, user, locale) {
        return Err(format!("{locale}: Android locale mismatch {phase} for user {user}: {response:?}"));
    }
    Ok(())
}

fn launch_ok(output: &str) -> bool {
    let mut statuses = output.lines().filter(|line| line.starts_with("Status:"));
    statuses.next() == Some("Status: ok") && statuses.next().is_none()
}

fn run(root: &Path) -> Result<(),String> {
    let user = cmd(&["shell", "am", "get-current-user"])?.trim().parse::<u32>()
        .map_err(|e| format!("Invalid Android user: {e}"))?;
    for (index, locale) in LANGUAGES.iter().enumerate() {
        cmd(&["shell","am","force-stop",PACKAGE])?;
        let result = cmd(&["shell","cmd","locale","set-app-locales",PACKAGE,"--locales",locale])?;
        if !result.trim().is_empty() {
            return Err(format!("{locale}: Android locale setter reported {result:?}"));
        }
        verify_locale(root, user, locale, "before-launch")?;
        let launch = cmd(&["shell","am","start","-W","-n",ACTIVITY])?;
        fs::write(root.join(format!("{locale}.launch.txt")), &launch).map_err(|e| e.to_string())?;
        if !launch_ok(&launch) {
            return Err(format!("{locale}: Android start did not complete: {launch:?}"));
        }
        let expected = CATALOG.lines().find_map(|line| {
            let mut fields = line.split('\t');
            if fields.next()? == "知识" { fields.nth(index) } else { None }
        }).ok_or("missing expected knowledge label")?;
        let mut matched: Option<String> = None;
        for _ in 0..12 {
            sleep(Duration::from_secs(2));
            let xml = android_fresh_hierarchy::fresh_hierarchy(cmd,"/sdcard/locale_acceptance.xml",3)?;
            if android_launcher_overlay::wait_once(root, &xml, cmd)? {continue;}
            fs::write(root.join(format!("{locale}.xml")), &xml).map_err(|e|e.to_string())?;
            // Check a real translated navigation label, not a locale setting alone.
            if let Some(label) = android_locale_probe_text::matched_navigation_label(locale, expected, &xml) {
                matched = Some(label.to_owned());
                break;
            }
        }
        let png = Command::new("adb").args(["exec-out","screencap","-p"]).output().map_err(|e|e.to_string())?;
        if png.status.success() && png.stdout.starts_with(b"\x89PNG") {
            fs::write(root.join(format!("{locale}.png")),png.stdout).map_err(|e|e.to_string())?;
        }
        verify_locale(root, user, locale, "after-ui")?;
        let matched = matched.ok_or_else(|| format!("{locale}: translated Knowledge navigation label {expected:?} not found despite confirmed Android locale before launch and after observation"))?;
        println!("PASS {locale}: {matched} (catalog: {expected})");
    }
    Ok(())
}
fn main() {
    let root = Path::new("locale_evidence");
    fs::create_dir_all(root).expect("create locale evidence");
    if let Err(error) = run(root) { eprintln!("{error}"); std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_single_requested_locale_for_this_package_and_user() {
        let reply = |tag: &str| format!("Locales for {PACKAGE} for user 10 are [{tag}]\r\n");
        for tag in LANGUAGES {
            assert!(locale_matches(&reply(tag), 10, tag));
        }
        assert!(locale_matches(&reply("in-ID"), 10, "id-ID"));
        for other in ["", "id", "id-US", "en-US", "pt-BR", "id-ID,en-US", "en-US,id-ID"] {
            assert!(!locale_matches(&reply(other), 10, "id-ID"));
        }
        let valid = reply("id-ID");
        assert!(!locale_matches(&valid, 0, "id-ID"));
        assert!(!locale_matches(&valid.replace(PACKAGE, "other.app"), 10, "id-ID"));
        assert!(!locale_matches(&valid.repeat(2), 10, "id-ID"));
        assert!(!locale_matches("Remote Exception: binder failed", 10, "id-ID"));
        assert!(!locale_matches("Unknown package com.ofairyo.gridtimer", 10, "id-ID"));
    }

    #[test]
    fn successful_shell_status_alone_cannot_prove_startup() {
        assert!(launch_ok("Starting: Intent\r\nStatus: ok\r\nComplete\r\n"));
        assert!(!launch_ok(""));
        assert!(!launch_ok("Status: timeout\nComplete"));
        assert!(!launch_ok("Status: ok\nStatus: timeout"));
    }

    #[test]
    fn confirmed_indonesian_still_rejects_the_english_screen() {
        let column = LANGUAGES.iter().position(|tag| *tag == "id-ID").unwrap() + 1;
        let expected = CATALOG.lines().find(|line| line.starts_with("知识\t"))
            .unwrap().split('\t').nth(column).unwrap();
        assert_eq!(expected, "Pengetahuan");
        let check = |xml| android_locale_probe_text::matched_navigation_label("id-ID", expected, xml);
        assert_eq!(check(r#"<node text="Knowledge"/>"#), None);
        assert_eq!(check(r#"<node text="Pengetahuan"/>"#), Some(expected));
    }
}
