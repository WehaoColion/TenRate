//! 3.0.3.149 - Check an empty hosted emulator before installing the signed package.
mod android_fresh_hierarchy;
mod android_launcher_overlay;
mod android_launcher_ready;
use std::{env, fs, path::Path, process::Command, thread::sleep, time::Duration};

fn cmd(args: &[&str]) -> Result<String, String> {
    let out = Command::new("adb").args(args).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("adb {args:?}: {}", String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
fn dump() -> Result<String, String> {
    android_fresh_hierarchy::fresh_hierarchy(cmd, "/sdcard/preinstall_home.xml", 4)
}
fn main() -> Result<(), String> {
    if env::var("RUNNER_ENVIRONMENT").as_deref() != Ok("github-hosted")
        || env::var("GITHUB_ACTIONS").as_deref() != Ok("true")
        || !cmd(&["get-serialno"])?.starts_with("emulator-")
        || cmd(&["shell","getprop","ro.kernel.qemu"])?.trim() != "1"
        || !cmd(&["shell","pm","list","packages","com.ofairyo.gridtimer"])?.trim().is_empty()
    {
        return Err("Requires a clean, hosted Android emulator before app installation".into());
    }
    let root = Path::new("preinstall");
    fs::create_dir_all(root).map_err(|e| e.to_string())?;
    // Isolate initial Pixel launcher setup from the application measurements.
    cmd(&["shell","am","start","-W","-a","android.settings.SETTINGS"])?;
    sleep(Duration::from_secs(45));
    let result = android_launcher_ready::await_home(root);
    if let Ok(ui) = dump() {
        fs::write(root.join("final.xml"),ui).map_err(|e| e.to_string())?;
    }
    if let Ok(events) = cmd(&["logcat","-b","events","-d","-s","am_anr:I","am_crash:I"]) {
        fs::write(root.join("startup-events.txt"),events).map_err(|e| e.to_string())?;
    }
    result
}
