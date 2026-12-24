//! A fifth native-display replay, AFTER four untraced comparisons and the scored gate.
//! The parent guard restricts use to a disposable, signed-APK GitHub-hosted emulator.
use super::*;
use std::time::Instant;

const CONFIG: &str = include_str!("android_directory_trace.pbtxt");
const QUERY: &str = include_str!("android_directory_trace.sql");
const MAX_TRACE: usize = 16 * 1024 * 1024;

// /proc/uptime is CLOCK_BOOTTIME with centisecond precision on these emulators.
fn uptime_ns(s: &str) -> Option<u64> {
    let (sec, cs) = s.split_ascii_whitespace().next()?.split_once('.')?;
    if sec.is_empty() || cs.len() != 2 || !sec.bytes().chain(cs.bytes()).all(|b| b.is_ascii_digit())
    {
        return None;
    }
    sec.parse::<u64>()
        .ok()?
        .checked_mul(1_000_000_000)?
        .checked_add(cs.parse::<u64>().ok()? * 10_000_000)
}

// Reject truncated or arbitrary data, not merely small files. This checks protobuf
// framing only; usable FrameTimeline/atrace tracks must be verified separately.
fn framed(bytes: &[u8]) -> bool {
    if !(1024..=MAX_TRACE).contains(&bytes.len()) {
        return false;
    }
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != 0x0a {
            return false;
        }
        i += 1;
        let mut length = 0u32;
        let mut complete = false;
        for j in 0..5 {
            let Some(&b) = bytes.get(i) else {
                return false;
            };
            i += 1;
            if j == 4 && b > 15 {
                return false;
            }
            length |= u32::from(b & 127) << (7 * j);
            if b < 128 {
                complete = true;
                break;
            }
        }
        if !complete || length as usize > bytes.len() - i {
            return false;
        }
        i += length as usize;
    }
    true
}

// ADB's host stdin is closed. Generate the config in the guest shell and feed
// Perfetto a pipe, as in the working timer capture on the same API 35/36 jobs.
// Avoid a here-document (both .134 jobs received zero bytes). Quote literal
// data so that future pbtxt comments/strings cannot become shell commands.
fn start_command(boot: &str, path: &str, config: &str) -> String {
    let quote = |value: &str| format!("'{}'", value.replace('\'', "'\\''"));
    let boot = quote(boot);
    let path = quote(path);
    let config = quote(config);
    format!(
        "test \"$(cat /proc/sys/kernel/random/boot_id)\" = {boot} && test ! -e {path} && \
         printf '%s' {config} | perfetto --background-wait --txt -c - -o {path}"
    )
}

pub(super) fn collect(
    device: &Device<'_>,
    hosted: &Hosted,
    gate: &Gate,
    out: &Path,
) -> Result<(), String> {
    let identity = Identity::read(device, gate)?;
    if !Display::read(device)?.pristine() {
        return Err("Trace requires the unchanged native display".into());
    }
    let root = device.route(false)?;
    let (x, y) = root.anchors[4].center();
    let boot = &gate.boot;
    let path = format!(
        "/data/misc/perfetto-traces/tenrate-dir-{}-{}-{}.pftrace",
        hosted.run, hosted.attempt, gate.api
    );
    // Fields used in the command have previously passed exact boot/API and numeric
    // identity checks. Never signal other sessions or overwrite an existing trace.
    if !valid_boot(boot)
        || ![&hosted.run, &hosted.attempt, &gate.api]
            .iter()
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err("Invalid trace target".into());
    }
    let now = Instant::now();
    let start_cmd = start_command(boot, &path, CONFIG);
    let pid = device
        .shell(&[&start_cmd])?
        .trim()
        .parse::<u32>()
        .ok()
        .filter(|p| *p > 1)
        .ok_or("Perfetto did not acknowledge startup with a PID")?;
    let live =
        format!("test \"$(cat /proc/sys/kernel/random/boot_id)\" = {boot} && test -d /proc/{pid}");
    device.shell(&[&live])?;
    let begin =
        uptime_ns(&device.shell(&["cat", "/proc/uptime"])?).ok_or("Invalid start uptime")?;
    android_knowledge_motion_replay::replay(
        &x,
        &y,
        |args| device.command(args).map(|_| ()),
        sleep,
    )?;
    let end = uptime_ns(&device.shell(&["cat", "/proc/uptime"])?)
        .and_then(|t| t.checked_add(10_000_000))
        .ok_or("Invalid end uptime")?;
    if end <= begin || now.elapsed() >= Duration::from_secs(34) {
        return Err("Replay exceeded trace window".into());
    }
    device.shell(&[&live])?; // entire replay was covered
    device.route(true)?;
    device.back()?;
    let restored = device.route(false)?;
    let dpi = Display::read(device)?.dpi();
    if !root.matches(dpi, &restored, dpi)
        || !Display::read(device)?.pristine()
        || Identity::read(device, gate)? != identity
    {
        return Err("Trace changed route, display or source identity".into());
    }
    // Let only our bounded session finish on its own. No kill, no cleanup of
    // arbitrary device files, and no unbounded guest-side polling command.
    loop {
        let state=device.shell(&[&format!("test \"$(cat /proc/sys/kernel/random/boot_id)\" = {boot} && if test -d /proc/{pid}; then echo running; else echo finished; fi")])?;
        if state == "finished" {
            break;
        }
        if state != "running" || now.elapsed() > Duration::from_secs(48) {
            return Err("Trace completion not verified".into());
        }
        sleep(Duration::from_millis(500));
    }
    let bytes = device.output(&["exec-out", "cat", &path])?.stdout;
    if !framed(&bytes) || device.boot()? != *boot {
        return Err("Incomplete trace file or changed boot".into());
    }
    let q = QUERY
        .replace("@START@", &begin.to_string())
        .replace("@END@", &end.to_string())
        .replace("@PID@", &identity.pid);
    fs::write(out.join("native-layer-query.sql"), q).map_err(|e| e.to_string())?;
    fs::write(out.join("native-layer-replay.pftrace"), bytes).map_err(|e| e.to_string())?;
    // This is the named throwaway capture created by this call on the same boot.
    device.shell(&[&format!(
        "test \"$(cat /proc/sys/kernel/random/boot_id)\" = {boot} && rm -f {path}"
    )])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "linux")]
    #[test]
    fn guest_receives_exact_config_with_closed_adb_stdin_and_keeps_guards() {
        use std::process::{Command, Stdio};
        let boot = fs::read_to_string("/proc/sys/kernel/random/boot_id").unwrap();
        let boot = boot.trim();
        assert!(valid_boot(boot));
        // This child stands in for the guest-side consumer; it cannot get bytes
        // from the host's stdin. No emulator or trace is required for this test.
        let run = |id: &str, path: &str, data: &str, consumer: &str| {
            let cmd = format!(
                "perfetto() {{ {consumer}; }}; {}",
                start_command(id, path, data)
            );
            Command::new("sh")
                .args(["-c", &cmd])
                .stdin(Stdio::null())
                .output()
                .unwrap()
        };
        let path = "/dev/null/tenrate-trace"; // cannot already exist
        let consumer = "test \"$#\" = 6 && test \"$1,$2,$3,$4,$5,$6\" = \
            '--background-wait,--txt,-c,-,-o,/dev/null/tenrate-trace' && cat";
        for data in [CONFIG, "# Bob's literal $ \\n $(printf BAD) %s\nend\n"] {
            let o = run(boot, path, data, consumer);
            assert!(o.status.success());
            assert_eq!(o.stdout, data.as_bytes());
        }
        for (id, path) in [("wrong-boot", path), (boot, "/dev/null")] {
            let o = run(id, path, CONFIG, "echo SHOULD_NOT_RUN");
            assert!(!o.status.success());
            assert!(o.stdout.is_empty());
        }
        assert_eq!(run(boot, path, CONFIG, "return 17").status.code(), Some(17));
    }
    #[test]
    fn centisecond_bounds_are_checked() {
        assert_eq!(uptime_ns("123.45 60.00"), Some(123450000000));
        for bad in ["3", "3.4", "-1.00", " +1.00", "12.x1", "18446744074.00"] {
            assert_eq!(uptime_ns(bad), None);
        }
    }
    #[test]
    fn reject_partial_and_non_trace_data() {
        let mut a = vec![10, 0x80, 8];
        a.extend([0; 1024]);
        assert!(framed(&a));
        a.pop();
        assert!(!framed(&a));
        a.push(0);
        a.push(10);
        assert!(!framed(&a));
        a.pop();
        a[0] = 0x0b;
        assert!(!framed(&a));
        for n in [vec![0; 1500], vec![10; 10], vec![255; 4096]] {
            assert!(!framed(&n));
        }
    }
}
