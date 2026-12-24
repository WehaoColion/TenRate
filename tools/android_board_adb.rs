//! Bounded host-side evidence collection for the Linux emulator board probe.
use std::{process::Output, time::Duration};

const DEADLINE: &str = "Board ADB deadline";
const EVIDENCE: &str = "Board ADB evidence failed";
const MISSING: &str = "Board ADB device disconnected";

pub fn is_terminal(error: &str) -> bool {
    error.starts_with(DEADLINE) || error.starts_with(EVIDENCE) || is_disconnected(error)
}

pub fn is_disconnected(error: &str) -> bool {
    error.starts_with(MISSING)
}

fn disconnected_stderr(stderr: &str) -> bool {
    stderr.lines().map(str::trim).any(|line| {
        let Some(message) = line.strip_prefix("adb: ").or_else(|| line.strip_prefix("error: ")) else {
            return false;
        };
        if message == "no devices/emulators found" {
            return true;
        }
        message.strip_prefix("device '").and_then(|s| s.strip_suffix("' not found"))
            .is_some_and(|serial| !serial.is_empty() && !serial.contains('\''))
    })
}

pub fn output(stage: &str, args: &[&str]) -> Result<Output, String> {
    output_with_limits(stage, args, Duration::from_secs(30), Duration::from_secs(2))
}

pub fn output_with_limits(
    stage: &str, args: &[&str], limit: Duration, kill_after: Duration,
) -> Result<Output, String> {
    invoke(stage, "adb", args, limit, kill_after)
}

pub fn text(stage: &str, args: &[&str]) -> Result<String, String> {
    Ok(String::from_utf8_lossy(&output(stage, args)?.stdout).into_owned())
}

fn invoke(stage: &str, program: &str, args: &[&str], limit: Duration, kill_after: Duration) -> Result<Output, String> {
    eprintln!("Board verification: {stage}: adb {args:?}");
    let output = platform_output(stage, program, args, limit, kill_after)?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let diagnosis = if disconnected_stderr(&stderr) { format!("{MISSING}: ") } else { String::new() };
        return Err(format!("{diagnosis}{stage}: adb {args:?} ({}): {}", output.status, stderr.trim()));
    }
    Ok(output)
}

#[cfg(target_os = "linux")]
pub(crate) fn platform_output(stage: &str, program: &str, args: &[&str], limit: Duration, kill_after: Duration) -> Result<Output, String> {
    linux::bounded_output(program, args, limit, kill_after, linux::EVIDENCE_LIMIT)
        .map_err(|error| match error {
            linux::Failure::Deadline(cleanup) => format!("{DEADLINE} after {limit:?}: {stage}: adb {args:?}{cleanup}"),
            linux::Failure::Capture(error, cleanup) => format!("{EVIDENCE}: {stage}: adb {args:?}: {error}{cleanup}"),
            linux::Failure::Launch(error) => format!("{EVIDENCE}: {stage}: launch adb {args:?}: {error}"),
        })
}

#[cfg(not(target_os = "linux"))]
pub(crate) fn platform_output(stage: &str, _: &str, _: &[&str], _: Duration, _: Duration) -> Result<Output, String> {
    Err(format!("{EVIDENCE}: {stage}: the board probe requires a Linux runner"))
}

#[cfg(target_os = "linux")]
mod linux {
    use std::{
        io::{self, Read},
        os::{fd::OwnedFd, unix::{net::UnixStream, process::CommandExt}},
        process::{Child, Command, ExitStatus, Output, Stdio},
        thread::{self, sleep},
        time::{Duration, Instant},
    };

    pub(super) const EVIDENCE_LIMIT: usize = 32 * 1024 * 1024; // Per stream.
    const POLL: Duration = Duration::from_millis(10);
    const SIGTERM: i32 = 15;
    const SIGKILL: i32 = 9;
    const ESRCH: i32 = 3;
    const ECHILD: i32 = 10;

    unsafe extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }

    pub(super) enum Failure {
        Deadline(String),
        Capture(io::Error, String),
        Launch(io::Error),
    }

    struct Capture {
        reader: UnixStream,
        bytes: Vec<u8>,
        eof: bool,
    }

    impl Capture {
        fn pair() -> io::Result<(Self, Stdio)> {
            // Only the probe endpoint is nonblocking. The client writes ordinary
            // stdout/stderr and cannot make the probe block on inherited writers.
            let (reader, writer) = UnixStream::pair()?;
            reader.set_nonblocking(true)?;
            Ok((Self { reader, bytes: Vec::new(), eof: false }, Stdio::from(OwnedFd::from(writer))))
        }

        fn drain(&mut self, limit: usize, deadline: Instant) -> io::Result<()> {
            let mut buffer = [0; 16 * 1024];
            // Yield to the other stream and the clock even if a producer writes
            // continuously. The evidence cap applies before allocation.
            for _ in 0..16 {
                if self.eof || Instant::now() >= deadline { break; }
                match self.reader.read(&mut buffer) {
                    Ok(0) => self.eof = true,
                    Ok(count) => {
                        if count > limit - self.bytes.len() {
                            return Err(io::Error::other(format!("output exceeded the {limit}-byte evidence cap")));
                        }
                        self.bytes.try_reserve(count).map_err(io::Error::other)?;
                        self.bytes.extend_from_slice(&buffer[..count]);
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => return Err(error),
                }
            }
            Ok(())
        }
    }

    // Hold the direct child unreaped while either proof stream remains open.
    // The group ID is its PID and cannot be recycled before that child is
    // reaped. On failure signal the owned group *before* any wait/reap.
    struct ChildGroup(Option<Child>);

    impl ChildGroup {
        fn signal(&self, signal: i32) -> io::Result<()> {
            let Some(child) = &self.0 else { return Ok(()); };
            let pid = i32::try_from(child.id()).map_err(io::Error::other)?;
            if pid <= 1 { return Err(io::Error::other("invalid owned ADB process group")); }
            // SAFETY: Command::process_group(0) created this exact group. Its
            // numeric identity is reserved by the still-unreaped direct child.
            if unsafe { kill(-pid, signal) } == 0 { return Ok(()); }
            let error = io::Error::last_os_error();
            // No members left to signal (e.g. only the exited leader remains).
            if error.raw_os_error() == Some(ESRCH) { Ok(()) } else { Err(error) }
        }

        fn try_reap(&mut self) -> io::Result<Option<ExitStatus>> {
            let Some(child) = &mut self.0 else { return Ok(None); };
            let status = child.try_wait();
            if matches!(status, Ok(Some(_))) || status.as_ref().err().and_then(io::Error::raw_os_error) == Some(ECHILD) {
                // Never send another group signal once the leader is reaped
                // or the OS says we no longer own it.
                self.0.take();
            }
            status
        }

        fn reap_after_kill(&mut self) -> io::Result<()> {
            match self.try_reap() {
                Ok(Some(_)) => return Ok(()),
                Ok(None) => {}
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
            // KILL and waitability are not atomic. A reaper thread owns the
            // direct child until wait completes; no post-grace wait can block
            // the probe or hold a capture endpoint.
            if let Some(mut child) = self.0.take() {
                thread::Builder::new().name("board-adb-reaper".into()).spawn(move || {
                    let _ = child.wait();
                })?;
            }
            Ok(())
        }

        fn terminate(&mut self, kill_at: Instant) -> String {
            let term = self.signal(SIGTERM);
            sleep(kill_at.saturating_duration_since(Instant::now()));
            let kill = self.signal(SIGKILL);
            let reap = self.reap_after_kill();
            let mut detail = String::new();
            for (step, result) in [("TERM", term), ("KILL", kill), ("reap", reap)] {
                if let Err(error) = result { detail.push_str(&format!("; {step}: {error}")); }
            }
            detail
        }
    }

    impl Drop for ChildGroup {
        fn drop(&mut self) {
            if self.0.is_some() {
                let _ = self.signal(SIGKILL);
                let _ = self.reap_after_kill();
            }
        }
    }

    pub(super) fn bounded_output(program: &str, args: &[&str], limit: Duration, kill_after: Duration, cap: usize) -> Result<Output, Failure> {
        let capture_error = |error| Failure::Capture(error, String::new());
        let deadline = Instant::now() + limit;
        let hard_stop = deadline + kill_after;
        let (mut stdout, out_writer) = Capture::pair().map_err(capture_error)?;
        let (mut stderr, err_writer) = Capture::pair().map_err(capture_error)?;
        let mut group = ChildGroup(Some(Command::new(program)
            .env("LC_ALL", "C")
            .args(args)
            .stdin(Stdio::null())
            .stdout(out_writer)
            .stderr(err_writer)
            .process_group(0)
            .spawn()
            .map_err(Failure::Launch)?));

        loop {
            if Instant::now() >= deadline {
                return Err(Failure::Deadline(group.terminate(hard_stop)));
            }
            for (name, capture) in [("stdout", &mut stdout), ("stderr", &mut stderr)] {
                if let Err(error) = capture.drain(cap, deadline) {
                    let error = io::Error::other(format!("{name}: {error}"));
                    return Err(Failure::Capture(error, group.terminate((Instant::now() + kill_after).min(hard_stop))));
                }
            }
            if stdout.eof && stderr.eof && Instant::now() < deadline {
                match group.try_reap() {
                    Ok(Some(status)) => {
                        // Completion first observed after the deadline is not
                        // evidence, even if the child reports success.
                        if Instant::now() >= deadline {
                            return Err(Failure::Deadline(String::new()));
                        }
                        return Ok(Output { status, stdout: stdout.bytes, stderr: stderr.bytes });
                    }
                    Ok(None) => {}
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => return Err(Failure::Capture(error, group.terminate((Instant::now() + kill_after).min(hard_stop)))),
                }
            }
            sleep(POLL.min(deadline.saturating_duration_since(Instant::now())));
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::{fs, io::ErrorKind, path::PathBuf, thread::sleep, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};

    struct FakeAdb {
        root: PathBuf,
        shell: &'static str,
        script: PathBuf,
    }

    impl FakeAdb {
        fn new() -> Self { Self::with_shell("/bin/sh") }

        fn with_shell(shell: &'static str) -> Self {
            let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let root = std::env::temp_dir().join(format!("tenrate-board-adb-{}-{nonce}", std::process::id()));
            fs::create_dir(&root).unwrap();
            let script = root.join("adb");
            fs::write(&script, r#"#!/bin/sh
set -eu
case "$*" in
    'exec-out screencap -p')
        test "$#" = 3
        (printf '\211PNG\r\n\032\n'; head -c 1048576 /dev/zero) &
        out=$!
        head -c 1048576 /dev/zero >&2 &
        err=$!
        wait "$out"
        wait "$err"
        ;;
    'shell input tap 120 240')
        test "$#" = 5
        printf 'transport rejected' >&2
        exit 23
        ;;
    'shell dump-missing')
        printf "adb: device 'emulator-5554' not found\n" >&2
        exit 1
        ;;
    'shell dump-not-ready')
        printf 'ERROR: could not get idle state\n' >&2
        exit 1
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
        trap '' TERM
        sleep 60 &
        cat "/proc/$$/stat" "/proc/$!/stat" > "${0%/*}/blocked-processes"
        trap 'printf 0 > "${0%/*}/term-exit"; exit 0' TERM
        wait
        ;;
    'shell early-zero')
        test "$#" = 2
        trap '' TERM
        sleep 60 &
        cat "/proc/$$/stat" "/proc/$!/stat" > "${0%/*}/blocked-processes"
        exit 0
        ;;
    'shell detached-writer')
        test "$#" = 2
        setsid /bin/sh -eu -c '
            cat "/proc/$$/stat" > "$1/detached-process"
            steps=0
            while [ -d "$1" ] && [ ! -f "$1/release-writer" ] && [ "$steps" -lt 100 ]; do
                sleep 0.05
                steps=$((steps + 1))
            done
        ' fixture "${0%/*}" &
        while [ ! -s "${0%/*}/detached-process" ]; do sleep 0.01; done
        exit 0
        ;;
    'shell oversized-stdout')
        printf '\211PNG\r\n\032\n<hierarchy></hierarchy>'
        head -c 1048576 /dev/zero
        ;;
    'shell oversized-stderr')
        head -c 1048576 /dev/zero >&2
        ;;
    'shell flood-stdout'|'shell flood-stderr')
        trap '' TERM
        if [ "$2" = flood-stdout ]; then
            cat /dev/zero &
            producer=$!
            head -c 524288 /dev/zero >&2
        else
            cat /dev/zero >&2 &
            producer=$!
            head -c 524288 /dev/zero
        fi
        cat "/proc/$$/stat" "/proc/$producer/stat" > "${0%/*}/blocked-processes"
        wait
        ;;
    *) exit 64 ;;
esac
"#).unwrap();
            Self { root, shell, script }
        }

        fn argv<'a>(&'a self, args: &[&'a str]) -> Vec<&'a str> {
            // Execute the installed interpreter, not a generated executable
            // inode which can be briefly held writable by a parallel fork.
            std::iter::once(self.script.to_str().unwrap()).chain(args.iter().copied()).collect()
        }

        fn invoke(&self, stage: &str, args: &[&str], limit: Duration, kill_after: Duration) -> Result<Output, String> {
            invoke(stage, self.shell, &self.argv(args), limit, kill_after)
        }
    }

    impl Drop for FakeAdb {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.root); }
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
        let recorded = fs::read_to_string(adb.root.join("blocked-processes")).unwrap();
        let members: Vec<_> = recorded.lines().map(proc_identity).collect();
        assert_eq!(members.len(), 2, "both the ADB mock and its pipe-holding child must start");
        assert_ne!(members[0].0, members[1].0, "the fixture must exercise a distinct child");
        wait_until_stopped(&members);
        let until = Instant::now() + Duration::from_secs(1);
        while process_state(members[0].0, members[0].1).is_some() {
            assert!(Instant::now() < until, "direct ADB client was not reaped");
            sleep(Duration::from_millis(10));
        }
    }

    fn process_state(pid: u32, started: u64) -> Option<String> {
        const ESRCH: i32 = 3; // The task vanished after opening /proc/PID/stat.
        match fs::read_to_string(format!("/proc/{pid}/stat")) {
            Ok(stat) => {
                let (_, actual_started, state) = proc_identity(&stat);
                (actual_started == started).then(|| state.to_owned())
            }
            Err(error) if error.kind() == ErrorKind::NotFound || error.raw_os_error() == Some(ESRCH) => None,
            Err(error) => panic!("failed to inspect original child {pid}: {error}"),
        }
    }

    fn wait_until_stopped(members: &[(u32, u64, &str)]) {
        // The kernel may publish a descendant's exit state after the direct
        // child's reap. Wait for the original identities, not unrelated PIDs.
        let until = Instant::now() + Duration::from_secs(1);
        loop {
            let alive: Vec<_> = members.iter().filter_map(|&(pid, started, _)|
                process_state(pid, started)
                    .filter(|state| !matches!(state.as_str(), "Z" | "X" | "x"))
                    .map(|state| (pid, state))
            ).collect();
            if alive.is_empty() { break; }
            assert!(Instant::now() < until, "original child process(es) survived the deadline: {alive:?}");
            sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn adb_reports_confirmed_missing_device_separately_from_retryable_dump() {
        let adb = FakeAdb::new();
        let call = |cmd| adb.invoke("board", &["shell", cmd], Duration::from_secs(2), Duration::from_millis(50));
        let missing = call("dump-missing").unwrap_err();
        assert!(is_disconnected(&missing) && is_terminal(&missing));
        assert!(missing.contains("adb: device 'emulator-5554' not found"));
        assert!(!is_terminal(&call("dump-not-ready").unwrap_err()));
        assert!(disconnected_stderr("error: no devices/emulators found\r\n"));
        assert!(!disconnected_stderr("adb: device offline\nremote file not found\n"));
        assert!(!disconnected_stderr("shell log adb: device 'emulator-5554' not found"));
    }

    #[test]
    fn adb_binary_output_and_nonzero_status_preserve_the_real_argument_boundaries() {
        let adb = FakeAdb::new();
        let screenshot = adb.invoke("grid_02 PNG", &["exec-out", "screencap", "-p"], Duration::from_secs(5), Duration::from_secs(1)).unwrap();
        assert!(screenshot.stdout.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(screenshot.stdout.len(), 8 + 1_048_576);
        assert_eq!(screenshot.stderr.len(), 1_048_576);
        let error = adb.invoke("board confirmation", &["shell", "input", "tap", "120", "240"], Duration::from_secs(5), Duration::from_secs(1)).unwrap_err();
        assert!(error.contains("exit status: 23") && error.contains("transport rejected"));
        assert!(!is_terminal(&error));
        let missing = invoke("launch failure", &adb.root.join("missing-adb").to_string_lossy(), &[],
            Duration::from_secs(5), Duration::from_secs(1)).unwrap_err();
        assert!(missing.contains("launch failure: launch adb") && is_terminal(&missing), "{missing}");
    }

    #[test]
    fn blocked_adb_and_its_pipe_holding_child_end_at_a_named_deadline() {
        let adb = FakeAdb::new();
        let started = Instant::now();
        let error = adb.invoke("grid_02 scroll down", &[
            "shell", "input", "swipe", "540", "1700", "540", "850", "600",
        ], Duration::from_millis(500), Duration::from_millis(200)).unwrap_err();
        assert!(is_terminal(&error) && error.contains("grid_02 scroll down") && error.contains("swipe"), "{error}");
        assert!(started.elapsed().as_secs() < 5, "timed-out subprocess kept the pipes open");
        require_processes_stopped(&adb);
    }

    #[test]
    fn a_child_exiting_zero_after_term_still_fails_the_deadline() {
        let adb = FakeAdb::with_shell("/bin/bash");
        let error = adb.invoke("grid_03 scroll down", &[
            "shell", "input", "swipe", "540", "1800", "540", "850", "600",
        ], Duration::from_millis(500), Duration::from_millis(400)).unwrap_err();
        assert!(is_terminal(&error), "{error}");
        assert_eq!(fs::read(adb.root.join("term-exit")).unwrap(), b"0");
        require_processes_stopped(&adb);
    }

    #[test]
    fn zero_exit_cannot_certify_incomplete_output_from_an_inherited_writer() {
        let adb = FakeAdb::new();
        let error = adb.invoke("grid_04 screenshot", &["shell", "early-zero"],
            Duration::from_millis(500), Duration::from_millis(100)).unwrap_err();
        assert!(error.starts_with(DEADLINE), "{error}");
        require_processes_stopped(&adb);
    }

    #[test]
    fn outside_group_writer_cannot_keep_host_capture_open_after_deadline() {
        let adb = FakeAdb::with_shell("/bin/bash");
        let start = Instant::now();
        let error = adb.invoke("grid_05 screenshot", &["shell", "detached-writer"],
            Duration::from_millis(600), Duration::from_millis(100)).unwrap_err();
        assert!(error.starts_with(DEADLINE), "{error}");
        assert!(start.elapsed() < Duration::from_secs(3));
        let recorded = fs::read_to_string(adb.root.join("detached-process")).unwrap();
        let member = proc_identity(&recorded);
        // The fixture is outside the ADB group and still holds the writer.
        // The host returned without EOF and did not signal the other session.
        assert!(process_state(member.0, member.1).is_some_and(|state| !matches!(state.as_str(), "Z" | "X" | "x")));
        fs::write(adb.root.join("release-writer"), []).unwrap();
        wait_until_stopped(&[member]);
    }

    #[test]
    fn oversized_stdout_and_stderr_fail_without_accepting_truncated_evidence() {
        let adb = FakeAdb::new();
        for kind in ["oversized-stdout", "oversized-stderr"] {
            match linux::bounded_output(adb.shell, &adb.argv(&["shell", kind]), Duration::from_secs(5),
                Duration::from_millis(50), 64 * 1024)
            {
                Err(linux::Failure::Capture(error, cleanup)) => {
                    assert!(error.to_string().contains("65536-byte evidence cap"), "{error}");
                    let stream = kind.strip_prefix("oversized-").unwrap();
                    assert!(error.to_string().starts_with(stream), "{error}");
                    assert!(cleanup.is_empty(), "{cleanup}");
                }
                Err(linux::Failure::Launch(error)) => panic!("{kind} launch failed: {error}"),
                Err(linux::Failure::Deadline(cleanup)) => panic!("{kind} unexpectedly timed out: {cleanup}"),
                Ok(output) => panic!("{kind} returned status {} with {} stdout bytes and {} stderr bytes",
                    output.status, output.stdout.len(), output.stderr.len()),
            }
        }
    }

    #[test]
    fn continuous_writes_do_not_starve_the_other_stream_or_the_clock() {
        for phase in ["flood-stdout", "flood-stderr"] {
            let adb = FakeAdb::new();
            let start = Instant::now();
            let error = adb.invoke(phase, &["shell", phase],
                Duration::from_millis(700), Duration::from_millis(100)).unwrap_err();
            assert!(error.starts_with(DEADLINE), "{error}");
            assert!(start.elapsed() < Duration::from_secs(3));
            // The shell only recorded the process identities after completing
            // a larger-than-socket-buffer write on the OTHER stream.
            require_processes_stopped(&adb);
        }
    }
}
