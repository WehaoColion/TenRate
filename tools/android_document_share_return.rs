//! Return from the OS image chooser before a new long-document fixture starts.
//! The synthetic CI guest is pinned by the parent. No share target is selected.
use super::super::{attr, command, key, tree, APP};
use std::{fs, path::Path, thread::sleep, time::Duration};
const RESOLVER: &str = "com.android.intentresolver";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen { ImageChooser, Application, Other }

fn classify(xml: &str, focus: &str) -> Screen {
    // The accessibility hierarchy and window manager must agree. In particular,
    // the dialog's target-app icons are *not* evidence their app is foreground.
    let mut lines = focus.lines().map(str::trim).filter(|s| s.starts_with("mCurrentFocus="));
    let Some(parts) = lines.next().and_then(|s| s.strip_prefix("mCurrentFocus=Window{"))
        .and_then(|s| s.strip_suffix('}')) else {return Screen::Other;};
    let fields: Vec<_> = parts.split_ascii_whitespace().collect();
    if lines.next().is_some() || fields.len() != 3 || fields[1] != "u0" ||
        !xml.contains("<hierarchy") || !xml.trim_end().ends_with("</hierarchy>") {return Screen::Other;}
    let (owner, screen) = match fields[2] {
        "com.android.intentresolver/com.android.intentresolver.ChooserActivityLauncher" |
        "com.android.intentresolver/.ChooserActivity" |
        "com.android.intentresolver/com.android.intentresolver.ChooserActivity" |
        "com.android.intentresolver/com.android.internal.app.ChooserActivity" =>
            (RESOLVER, Screen::ImageChooser),
        "com.ofairyo.gridtimer/.MainActivity" |
        "com.ofairyo.gridtimer/com.ofairyo.gridtimer.MainActivity" => (APP, Screen::Application),
        _ => return Screen::Other,
    };
    let mut header=false; let mut preview=false; let mut list=false; let mut content=false;
    for node in xml.split("<node ").skip(1) {
        let Some((head,_))=node.split_once('>') else {return Screen::Other;};
        if attr(head,"package") != owner {return Screen::Other;}
        match attr(head,"resource-id").as_str() {
            "android:id/chooser_header" => header=true,
            "com.android.intentresolver:id/scrollable_image_preview" => preview=true,
            "android:id/resolver_list" => list=true,
            "android:id/content" => content=true,
            _=>(),
        }
    }
    if (screen==Screen::ImageChooser && header && preview && list) ||
        (screen==Screen::Application && content) {screen} else {Screen::Other}
}

fn transition(mut observe: impl FnMut(&str) -> Result<Screen,String>,
              back: impl FnOnce() -> Result<(),String>) -> Result<(),String> {
    // PNG generation may finish before the chooser opens. Only retry read-only
    // observations; never treat a missing chooser as proof of a successful handoff.
    for i in 0..6 {
        if observe(&format!("10_chooser_before_{i}"))? == Screen::ImageChooser {
            back()?; // one input only; an ambiguous result is terminal
            for j in 0..6 {
                if observe(&format!("11_chooser_after_{j}"))? == Screen::Application { return Ok(()); }
            }
            return Err("Single Back sent; no verified foreground TenRate window. Long fixtures not run".into());
        }
    }
    Err("No verified foreground Android image chooser. No Back sent; long fixtures not run".into())
}

pub(super) fn restore(out: &Path) -> Result<(),String> {
    transition(|label| {
        let xml=tree()?;
        // Do not pipe through head: read the whole dump and fail on a producer error.
        let focus=command(&["shell",
            "set -o pipefail && dumpsys -t 12 window | sed -n '/^[[:space:]]*mCurrentFocus=/p; /DUMP TIMEOUT/p; /DUMP SKIPPED/p; /Permission Denial/p'"])?;
        if focus.contains("DUMP TIMEOUT") || focus.contains("DUMP SKIPPED") || focus.contains("Permission Denial") {
            return Err("Incomplete window focus observation".into());
        }
        fs::write(out.join(format!("{label}.xml")), &xml).map_err(|e|e.to_string())?;
        fs::write(out.join(format!("{label}_focus.txt")), &focus).map_err(|e|e.to_string())?;
        let screen=classify(&xml,&focus);
        if screen==Screen::Other { sleep(Duration::from_millis(220)); }
        Ok(screen)
    }, || key("KEYCODE_BACK"))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn xml(pkg: &str, ids: &[&str]) -> String {
        let nodes=ids.iter().map(|id|format!(r#"<node package="{pkg}" resource-id="{id}"/>"#)).collect::<String>();
        format!("<hierarchy>{nodes}</hierarchy>")
    }
    fn focus(target:&str)->String {format!(" mCurrentFocus=Window{{abc u0 {target}}}")}
    #[test] fn true_image_chooser_and_true_app_only() {
        let chooser=xml(RESOLVER,&["android:id/chooser_header","com.android.intentresolver:id/scrollable_image_preview","android:id/resolver_list"]);
        let f=focus("com.android.intentresolver/.ChooserActivity");
        assert_eq!(classify(&chooser,&f),Screen::ImageChooser);
        let launcher=focus("com.android.intentresolver/com.android.intentresolver.ChooserActivityLauncher");
        assert_eq!(classify(&chooser,&launcher),Screen::ImageChooser);
        assert_eq!(classify(&chooser,&launcher.replace("Launcher","LauncherExtra")),Screen::Other);
        assert_eq!(classify(&chooser.replace("scrollable_image_preview","text_preview"),&launcher),Screen::Other);
        let app=xml(APP,&["android:id/content"]);
        let a=focus("com.ofairyo.gridtimer/.MainActivity");
        assert_eq!(classify(&app,&a),Screen::Application);
        for (x,y) in [(chooser.clone(),a.clone()),(app.clone(),f.clone()),(chooser.replace("scrollable_image_preview","text_preview"),f.clone()),
            (chooser.replacen(RESOLVER,"lookalike",1),f.clone()),(chooser.clone(),format!("{f}\n{a}")),
            (chooser.clone(),f.replace("Choos","FakeChoos")),(chooser.clone(),f.replace("u0","u10")),
            (chooser.replace("</hierarchy>",""),f),(app,a.replace("mCurrentFocus","mFocusedApp"))] {
            assert_eq!(classify(&x,&y),Screen::Other);
        }
    }
    #[test] fn one_back_then_positive_restoration_even_if_animations_delayed() {
        use Screen::*;
        let mut events=[Other,Application,ImageChooser,ImageChooser,Other,Application].into_iter();
        let mut backs=0;
        transition(|_|Ok(events.next().unwrap()),||{backs+=1;Ok(())}).unwrap();
        assert_eq!(backs,1);
        assert!(events.next().is_none());
    }
    #[test] fn no_blind_back_skipped_handoff_or_repeat_after_ambiguous_input() {
        use Screen::*;
        let mut backs=0;
        assert!(transition(|_|Ok(Other),||{backs+=1;Ok(())}).is_err()); assert_eq!(backs,0);
        assert!(transition(|_|Ok(Application),||{backs+=1;Ok(())}).is_err()); assert_eq!(backs,0);
        assert!(transition(|_|Ok(ImageChooser),||{backs+=1;Ok(())}).is_err()); assert_eq!(backs,1);
        let mut reads=0;
        assert!(transition(|_|{reads+=1;Ok(ImageChooser)},||{backs+=1;Err("transport".into())}).is_err());
        assert_eq!((reads,backs),(1,2));
        assert!(transition(|_|Err("missing fresh XML".into()),||{backs+=1;Ok(())}).is_err());
        assert_eq!(backs,2);
    }
}
