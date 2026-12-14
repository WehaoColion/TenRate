//! Bounded host-side evidence collection for the Linux emulator board probe.
use std::process::{Command, Output};

const DEADLINE: &str = "Board ADB deadline";

pub fn is_deadline(error: &str) -> bool {
    error.starts_with(DEADLINE)
}

pub fn output(stage: &str, args: &[&str]) -> Result<Output, String> {
    invoke(stage, "adb", args, "30s", "2s")
}

pub fn text(stage: &str, args: &[&str]) -> Result<String, String> {
    Ok(String::from_utf8_lossy(&output(stage, args)?.stdout).into_owned())
}

fn invoke(stage: &str, program: &str, args: &[&str], limit: &str, kill_after: &str) -> Result<Output, String> {
    eprintln!("Board verification: {stage}: adb {args:?}");
    // Hosted Ubuntu supplies GNU timeout. Its default process group prevents
    // a stuck child keeping the output pipes open after TERM; KILL handles
    // ignored TERM. Command::output drains both streams and waits for timeout.
    let output = Command::new("timeout")
        .env("LC_ALL", "C")
        .args(["--verbose", "--kill-after", kill_after, limit, program])
        .args(args)
        .output()
        .map_err(|error| format!("{stage}: launch bounded adb {args:?}: {error}"))?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    // KILL may terminate the timeout wrapper as well as the ADB client.
    if output.status.code() == Some(124)
        || (!output.status.success() && stderr.contains("timeout: sending signal KILL to command"))
    {
        return Err(format!("{DEADLINE} after {limit}: {stage}: adb {args:?} ({})", output.status));
    }
    if !output.status.success() {
        return Err(format!("{stage}: adb {args:?} ({}): {}", output.status, stderr.trim()));
    }
    Ok(output)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::{fs, io::ErrorKind, os::unix::fs::PermissionsExt, path::PathBuf, thread::sleep, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

    struct FakeAdb(PathBuf);

    impl FakeAdb {
        fn new() -> Self {
            let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let root = std::env::temp_dir().join(format!("tenrate-board-adb-{}-{nonce}", std::process::id()));
            fs::create_dir(&root).unwrap();
            let script = root.join("adb");
            fs::write(&script, r#"#!/bin/sh
set -eu
case "$*" in
    'exec-out screencap -p')
        test "$#" = 3
        printf '\211PNG\r\n\032\n'
        head -c 131072 /dev/zero
        head -c 131072 /dev/zero >&2
        ;;
    'shell input tap 120 240')
        test "$#" = 5
        printf 'transport rejected' >&2
        exit 23
        ;;
    'shell input swipe 540 1700 540 850 600')
        test "$#" = 8
        trap '' TERM
        sleep 60 &
        cat "/proc/$$/stat" "/proc/$!/stat" > "${0%/*}/blocked-processes"
        wait
        ;;
    'shell input swipe 540 1800 540 850 600')
        test "$#" = 8
        trap 'exit 0' TERM
        while :; do sleep 60; done
        ;;
    *) exit 64 ;;
esac
"#).unwrap();
            fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
            Self(root)
        }

        fn program(&self) -> String { self.0.join("adb").into_os_string().into_string().unwrap() }
    }

    impl Drop for FakeAdb {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    fn proc_identity(stat: &str) -> (u32, u64, &str) {
        let (pid, _) = stat.split_once(" (").expect("Linux stat PID");
        // The executable name is parenthesized and may itself contain spaces
        // or parentheses. In the remaining fields, state is #3 and starttime #22.
        let (_, fields) = stat.rsplit_once(") ").expect("Linux stat fields");
        let mut fields = fields.split_whitespace();
        let state = fields.next().expect("Linux stat state");
        let starttime = fields.nth(18).expect("Linux stat starttime");
        (pid.parse().unwrap(), starttime.parse().unwrap(), state)
    }

    fn require_processes_stopped(adb: &FakeAdb) {
        const ESRCH: i32 = 3; // Linux: the task vanished after opening /proc/PID/stat.
        let recorded = fs::read_to_string(adb.0.join("blocked-processes")).unwrap();
        let members: Vec<_> = recorded.lines().map(proc_identity).collect();
        assert_eq!(members.len(), 2, "both the ADB mock and its pipe-holding child must start");
        assert_ne!(members[0].0, members[1].0, "the fixture must exercise a distinct child");

        // EOF and reaping the GNU timeout wrapper are not a synchronization
        // barrier for the kernel publishing exit state of its descendants.
        // Poll only the original identities, for a bounded window; a real
        // survivor still fails the test, and an unrelated reused PID does not.
        let until = Instant::now() + Duration::from_secs(1);
        loop {
            let alive: Vec<_> = members.iter().filter_map(|&(pid, started, _)| {
                match fs::read_to_string(format!("/proc/{pid}/stat")) {
                    Ok(stat) => {
                        let (_, actual_started, state) = proc_identity(&stat);
                        (actual_started == started && !matches!(state, "Z" | "X" | "x"))
                            .then(|| (pid, state.to_owned()))
                    }
                    Err(error) if error.kind() == ErrorKind::NotFound || error.raw_os_error() == Some(ESRCH) => None,
                    Err(error) => panic!("failed to inspect original child {pid}: {error}"),
                }
            }).collect();
            if alive.is_empty() { break; }
            assert!(Instant::now() < until, "original child process(es) survived the deadline: {alive:?}");
            sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn adb_binary_output_and_nonzero_status_preserve_the_real_argument_boundaries() {
        let adb = FakeAdb::new();
        let screenshot = invoke("grid_02 PNG", &adb.program(), &["exec-out", "screencap", "-p"], "5s", "1s").unwrap();
        assert!(screenshot.stdout.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(screenshot.stdout.len(), 8 + 131_072);
        assert_eq!(screenshot.stderr.len(), 131_072);
        let error = invoke("board confirmation", &adb.program(), &["shell", "input", "tap", "120", "240"], "5s", "1s").unwrap_err();
        assert!(error.contains("exit status: 23") && error.contains("transport rejected"));
        assert!(!is_deadline(&error));
    }

    #[test]
    fn blocked_adb_and_its_pipe_holding_child_end_at_a_named_deadline() {
        let adb = FakeAdb::new();
        let started = Instant::now();
        let error = invoke("grid_02 scroll down", &adb.program(), &[
            "shell", "input", "swipe", "540", "1700", "540", "850", "600",
        ], "0.2s", "0.2s").unwrap_err();
        assert!(is_deadline(&error) && error.contains("grid_02 scroll down") && error.contains("swipe"), "{error}");
        assert!(started.elapsed().as_secs() < 5, "timed-out subprocess kept the pipes open");
        require_processes_stopped(&adb);
    }

    #[test]
    fn a_child_exiting_zero_after_term_still_fails_the_deadline() {
        let adb = FakeAdb::new();
        let error = invoke("grid_03 scroll down", &adb.program(), &[
            "shell", "input", "swipe", "540", "1800", "540", "850", "600",
        ], "0.2s", "0.2s").unwrap_err();
        assert!(is_deadline(&error), "{error}");
    }
}
