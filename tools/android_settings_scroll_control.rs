//! 3.0.3.149 - After the product verdict, time the same scroll gesture on Android Settings.
//! No settings are selected or changed. The control cannot affect the product score.
mod android_frame_timings;
mod android_fresh_hierarchy;
use std::{env, fs, path::PathBuf, process::Command, thread::sleep, time::Duration};
const SETTINGS: &str = "com.android.settings";

fn adb(args: &[&str]) -> Result<String,String> {
    let out = Command::new("adb").args(args).output().map_err(|e| e.to_string())?;
    if !out.status.success() { return Err(format!("adb failed: {args:?}")); }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn screen() -> Result<String,String> {
    let xml = android_fresh_hierarchy::fresh_hierarchy(adb, "/sdcard/settings_compare.xml", 3)?;
    if !xml.contains("package=\"com.android.settings\"") || xml.contains("android:id/alertTitle") {
        return Err("No unblocked Android Settings window".into());
    }
    Ok(xml)
}

fn main() -> Result<(),String> {
    if env::var("RUNNER_ENVIRONMENT").as_deref() != Ok("github-hosted")
        || env::var("GITHUB_ACTIONS").as_deref() != Ok("true")
        || !adb(&["get-serialno"])?.starts_with("emulator-")
        || adb(&["shell","getprop","ro.kernel.qemu"])?.trim() != "1"
        || adb(&["emu","avd","name"])?.lines().next() != Some("test") {
        return Err("Requires the isolated Actions AVD".into());
    }
    let out = PathBuf::from(env::args_os().nth(1).ok_or("Missing evidence path")?);
    fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let size = adb(&["shell","wm","size"])?;
    if size.contains("Override size:") { return Err("Expected original display size".into()); }
    let (w, h) = size.trim().strip_prefix("Physical size: ").and_then(|s| s.split_once('x'))
        .ok_or("Invalid physical size")?;
    let (w,h)=(w.parse::<u32>().map_err(|e| e.to_string())?, h.parse::<u32>().map_err(|e| e.to_string())?);
    let x=(w/2).to_string();
    let top=(h*18/100).to_string();
    let bottom=(h*78/100).to_string();
    adb(&["shell","am","start","-W","-a","android.settings.SETTINGS"])?;
    sleep(Duration::from_secs(3));
    let before=screen()?;
    let swipe=|a: &str,b: &str| -> Result<(), String> {
        adb(&["shell","input","swipe",&x,a,&x,b,"440"])?;
        sleep(Duration::from_millis(950));
        Ok(())
    };
    adb(&["shell","dumpsys","gfxinfo",SETTINGS,"reset"])?;
    for _ in 0..2 { swipe(&bottom,&top)?; }
    let after=screen()?;
    if after==before { return Err("No movement in comparison list".into()); }
    for _ in 0..3 {swipe(&top,&bottom)?;}
    let frames=adb(&["shell","dumpsys","gfxinfo",SETTINGS,"framestats"])?;
    screen()?;
    let count=frames.lines().find_map(|l|l.trim().strip_prefix("Total frames rendered:")?.trim().parse::<u32>().ok())
        .ok_or("Missing control frame count")?;
    if count<10 {return Err("Control had too few frames".into());}
    let samples=android_frame_timings::Samples::parse(&frames);
    let check=samples.whole_scroll_budget(count);
    let report=format!("Settings control after score: {w}x{h}, rendered={count}, budget={check:?}\n{}\n",samples.report());
    print!("{report}");
    fs::write(out.join("settings-control.txt"),report).map_err(|e|e.to_string())?;
    fs::write(out.join("settings-frames.txt"),frames).map_err(|e|e.to_string())?;
    Ok(())
}
