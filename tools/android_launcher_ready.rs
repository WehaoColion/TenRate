use super::{android_launcher_overlay, cmd, dump};
use std::{path::Path, thread::sleep, time::{Duration, Instant}};

// The Pixel launcher on a fresh image can still be processing first boot
// after sys.boot_completed. Require a responsive home screen before starting
// the measured application. Never dismiss an application ANR.
pub fn await_home(root: &Path) -> Result<(), String> {
    await_home_observing_wait(root, |_, _, _| {})
}

// Observe the existing Wait command; do not add an ADB call, change its
// outcome, or claim that an acknowledged input command reached the dialog.
pub(super) fn await_home_observing_wait(
    root: &Path, mut observe: impl FnMut(Duration, Duration, bool),
) -> Result<(), String> {
    cmd(&["shell", "am", "start", "-W", "-a", "android.intent.action.MAIN",
        "-c", "android.intent.category.HOME"])?;
    let started = Instant::now();
    let mut ready = 0;
    while started.elapsed() < Duration::from_secs(90) {
        let xml = dump()?;
        if android_launcher_overlay::wait_once(root, &xml, |args| {
            let sent = started.elapsed();
            let result = cmd(args);
            observe(sent, started.elapsed(), result.is_ok());
            result
        })? {
            ready = 0;
            continue;
        }
        if xml.contains("package=\"com.google.android.apps.nexuslauncher\"")
            || xml.contains("package=\"com.android.launcher3\"") {
            ready += 1;
            if ready == 3 { return Ok(()); }
        } else {
            ready = 0;
        }
        sleep(Duration::from_secs(3));
    }
    Err("The emulator never presented a stable home screen before launch".into())
}
