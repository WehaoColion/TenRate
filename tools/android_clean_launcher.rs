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
fn require_empty_avd() -> Result<String, String> {
    let serial = cmd(&["get-serialno"])?.trim().to_owned();
    if env::var("RUNNER_ENVIRONMENT").as_deref() != Ok("github-hosted")
        || env::var("GITHUB_ACTIONS").as_deref() != Ok("true")
        || !serial.strip_prefix("emulator-").is_some_and(|p| p.parse::<u16>().is_ok())
        || cmd(&["emu", "avd", "name"])?.lines().next() != Some("test")
        || !matches!(cmd(&["shell", "getprop", "ro.build.version.sdk"])?.trim(), "35" | "36")
        || cmd(&["shell", "getprop", "sys.boot_completed"])?.trim() != "1"
        || !cmd(&["shell", "pm", "list", "packages", "com.android.settings"])?.lines().any(|s| s.trim()=="package:com.android.settings")
        || cmd(&["shell","getprop","ro.kernel.qemu"])?.trim() != "1"
        || !cmd(&["shell","pm","list","packages","com.ofairyo.gridtimer"])?.trim().is_empty()
    {
        return Err("Requires a clean, hosted Android emulator before app installation".into());
    }
    Ok(serial)
}
fn inspect(root: &Path) -> Result<(), String> {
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

fn boot() -> Result<String, String> {
    let id = cmd(&["shell", "cat", "/proc/sys/kernel/random/boot_id"])?.trim().to_owned();
    if id.len() != 36 || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
        return Err("Missing guest boot ID".into());
    }
    Ok(id)
}

fn main() -> Result<(), String> {
    let serial = require_empty_avd()?;
    let root = Path::new("preinstall");
    let prior = boot()?;
    let Err(e) = inspect(root) else { return Ok(()); };
    // No restart once the test package has been installed. A single new boot
    // is allowed only for the stock launcher's own first-boot dialog, before
    // any test action, after the normal three Wait attempts have failed.
    if !e.contains("Pixel Launcher hung more than three times")
        || require_empty_avd()? != serial || boot()? != prior
        || !android_launcher_overlay::is_waitable_launcher(&dump()?) {
        return Err(e);
    }
    eprintln!("Stock launcher blocked the uninstalled scenario: {e}. Preserving the evidence before one new guest boot.");
    fs::write(root.join("cold-launch.txt"), format!("device={serial}\nfirst={prior}\n{e}\n"))
        .map_err(|e| e.to_string())?;
    cmd(&["-s", &serial, "reboot"])?;
    let start = std::time::Instant::now();
    while start.elapsed() < Duration::from_secs(160) {
        sleep(Duration::from_secs(3));
        if cmd(&["-s", &serial, "shell", "getprop", "sys.boot_completed"]).as_deref().map(str::trim) != Ok("1") { continue; }
        let Ok(now) = boot() else { continue; };
        if now == prior || !require_empty_avd().is_ok_and(|s| s==serial) { continue; }
        sleep(Duration::from_secs(15));
        if require_empty_avd()? != serial { return Err("Guest changed".into()); }
        fs::write(root.join("new-boot.txt"), format!("device={serial}\nsecond={now}\n"))
            .map_err(|e| e.to_string())?;
        cmd(&["-s", &serial, "shell", "input", "keyevent", "82"])?;
        return inspect(&root.join("fresh-boot"));
    }
    Err("Uninstalled guest failed to return with a new boot ID".into())
}
