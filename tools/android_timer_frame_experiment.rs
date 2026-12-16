//! Opt-in timer diagnostics on a disposable signed-APK emulator only.
//! This binary is not called by, and supplies no verdict to, Android acceptance.

#[allow(dead_code)]
mod android_board_adb;
#[allow(dead_code)] // The reused acceptance budget is intentionally not called here.
mod android_frame_timings;
#[allow(dead_code)]
mod android_fresh_hierarchy;
#[allow(dead_code)] // Shared safe protobuf wire reader, not a directory measurement.
mod android_owner_buffer_proof;
#[allow(dead_code)]
#[path = "../native/gridtimer_native/src/android_release_identity.rs"]
mod android_release_identity;
mod android_timer_trace;

use std::{env, fs, path::{Path, PathBuf}, thread::sleep, time::{Duration, Instant}};

const PACKAGE: &str = "com.ofairyo.gridtimer";
const PAUSE: &str = "focus_timer_pause";
const RESUME: &str = "focus_timer_resume";
const WORK: &str = "game_timer_mode_work";
const SCALES: [&str; 3] = ["window_animation_scale", "transition_animation_scale", "animator_duration_scale"];
const STAGES: [&str; 7] = ["frame", "ui_draw", "render_queue", "render_sync", "render_draw", "swap", "submit_to_gpu_complete"];
const STATIONARY: Duration = Duration::from_secs(10);
const SETTLE: Duration = Duration::from_millis(950);
const POSITION_TOLERANCE_PX: u32 = 12;
type Rect = [i32; 4];

struct Device<'a> { serial: &'a str, xml_path: String }

impl Device<'_> {
    fn command(&self, stage: &str, args: &[&str]) -> Result<String, String> {
        let mut target = vec!["-s", self.serial];
        target.extend_from_slice(args);
        android_board_adb::text(stage, &target)
    }

    fn shell(&self, args: &[&str]) -> Result<String, String> {
        let mut shell = vec!["shell"];
        shell.extend_from_slice(args);
        self.command("timer frame experiment", &shell).map(|s| s.trim().to_owned())
    }

    fn tree(&self) -> Result<String, String> {
        android_fresh_hierarchy::fresh_hierarchy_while(
            |args| self.command("unmeasured screen observation", args),
            &self.xml_path,
            4,
            |error| !android_board_adb::is_terminal(error),
        )
    }

    fn swipe(&self, bounds: Rect, to_slots: bool, count: usize) -> Result<(), String> {
        let [left, top, right, bottom] = bounds;
        let x = ((left + right) / 2).to_string();
        let y = |pct: i32| (top + (bottom - top) * pct / 100).to_string();
        let (from, to) = if to_slots { (y(78), y(18)) } else { (y(18), y(78)) };
        for _ in 0..count {
            self.shell(&["input", "swipe", &x, &from, &x, &to, "440"])?;
            sleep(SETTLE);
        }
        Ok(())
    }

    fn top(&self, expected: State) -> Result<Reading, String> {
        let started = Instant::now();
        let xml = self.tree()?;
        let received = Instant::now();
        Reading::parse(&xml, expected, started, received)
    }

    fn switch(&self, current: State, next: State) -> Result<(), String> {
        if current == next { return Ok(()); }
        let [l, t, r, b] = self.top(current)?.control;
        self.shell(&["input", "tap", &((l + r) / 2).to_string(), &((t + b) / 2).to_string()])?;
        sleep(SETTLE);
        self.top(next)?;
        Ok(())
    }

    fn collect(&self, raw: &Path, gesture: impl FnOnce() -> Result<(), String>) -> Result<Metrics, String> {
        sleep(SETTLE);
        self.shell(&["dumpsys", "gfxinfo", PACKAGE, "reset"])?;
        let start = Instant::now();
        // No screenshot, screenrecord, XML dump, state toggle, or reset inside this window.
        gesture()?;
        let workload_ms = start.elapsed().as_millis();
        let frames = self.shell(&["dumpsys", "gfxinfo", PACKAGE, "framestats"])?;
        fs::write(raw, &frames).map_err(|e| e.to_string())?;
        Metrics::parse(&frames, workload_ms)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State { Running, Paused }
impl State {
    fn control(self) -> &'static str { if self == Self::Running { PAUSE } else { RESUME } }
    fn name(self) -> &'static str { if self == Self::Running { "running" } else { "paused" } }
}

#[derive(Clone, Copy)]
struct Node<'a> { id: &'a str, text: &'a str, description: &'a str, checked: bool, bounds: Rect }

fn attr<'a>(node: &'a str, name: &str) -> &'a str {
    let marker = format!("{name}=\"");
    let value = node.strip_prefix(&marker)
        .or_else(|| node.split_once(&format!(" {marker}")).map(|(_, value)| value));
    value.and_then(|rest| rest.split_once('"')).map_or("", |(value, _)| value)
}

fn nodes(xml: &str) -> Vec<Node<'_>> {
    xml.split("<node ").skip(1).filter_map(|body| {
        let head = body.split_once('>')?.0;
        if attr(head, "package") != PACKAGE || attr(head, "enabled") != "true" { return None; }
        let values: Vec<i32> = attr(head, "bounds").split(['[', ']', ',']).filter(|s| !s.is_empty())
            .map(str::parse).collect::<Result<_, _>>().ok()?;
        let bounds: Rect = values.try_into().ok()?;
        if bounds[2] <= bounds[0] || bounds[3] <= bounds[1] { return None; }
        Some(Node{
            id: attr(head, "resource-id").rsplit('/').next()?,
            text: attr(head, "text"),
            description: attr(head, "content-desc"),
            checked: attr(head, "checked") == "true" || attr(head, "selected") == "true",
            bounds,
        })
    }).collect()
}

#[derive(Clone, Debug)]
struct Viewport { window: Rect, slots: Vec<(u8, Rect)> }
impl Viewport {
    fn parse(nodes: &[Node<'_>]) -> Result<Self, String> {
        let window = nodes.iter().map(|n| n.bounds)
            .max_by_key(|b| (i64::from(b[2]) - i64::from(b[0])) * (i64::from(b[3]) - i64::from(b[1])))
            .ok_or("No visible TenRate window")?;
        let mut slots: Vec<_> = nodes.iter().filter_map(|n| {
            let slot: u8 = n.description.strip_prefix("任务 ")?.strip_suffix(" 时钟")?.parse().ok()?;
            Some((slot, n.bounds))
        }).collect();
        slots.sort_unstable_by_key(|(id, _)| *id);
        if slots.is_empty() || slots.iter().any(|(n, _)| !(1..=14).contains(n))
            || slots.windows(2).any(|w| w[0].0 + 1 != w[1].0) {
            return Err("No unique, contiguous visible board-slot anchors in the Chinese fixture".into());
        }
        Ok(Self { window, slots })
    }

    fn scrolled(xml: &str) -> Result<Self, String> {
        let nodes = nodes(xml);
        if nodes.iter().any(|n| matches!(n.id, PAUSE | RESUME)) {
            return Err("The measured scroll did not move past the timer controls".into());
        }
        let position = Self::parse(&nodes)?;
        if position.slots.last().is_none_or(|(n, _)| *n <= 2) {
            return Err("Scrolled sample did not reach the board rows beyond slots 01/02".into());
        }
        Ok(position)
    }

    fn matches(&self, other: &Self) -> bool {
        self.window == other.window && self.slots.len() == other.slots.len()
            && self.slots.iter().zip(&other.slots).all(|((a, l), (b, r))| a == b && near(*l, *r))
    }

    fn anchor(&self) -> String {
        self.slots.iter().map(|(slot, [l, t, r, b])| format!("{slot}:{l}:{t}:{r}:{b}"))
            .collect::<Vec<_>>().join("|")
    }
}

fn near(a: Rect, b: Rect) -> bool {
    a.into_iter().zip(b).all(|(x, y)| x.abs_diff(y) <= POSITION_TOLERANCE_PX)
}

struct Reading { seconds: u32, control: Rect, viewport: Viewport, started: Instant, received: Instant }

fn seconds(s: &str) -> Option<u32> {
    let mut parts = s.split(':');
    let mut field = || {
        let digits = parts.next()?;
        if digits.len() != 2 || !digits.bytes().all(|b| b.is_ascii_digit()) { return None; }
        digits.parse::<u32>().ok()
    };
    let (h, m, s) = (field()?, field()?, field()?);
    (parts.next().is_none() && m < 60 && s < 60).then_some(h * 3600 + m * 60 + s)
}

impl Reading {
    fn parse(xml: &str, state: State, started: Instant, received: Instant) -> Result<Self, String> {
        let nodes = nodes(xml);
        if !nodes.iter().any(|n| n.id == WORK && n.checked) {
            return Err("The Work mode must remain selected at the top of the same timer panel".into());
        }
        let buttons: Vec<_> = nodes.iter().filter(|n| matches!(n.id, PAUSE | RESUME)).collect();
        let [button] = buttons.as_slice() else { return Err("Expected one current timer action".into()); };
        if button.id != state.control() { return Err(format!("Expected {} Work timer", state.name())); }
        let clocks: Vec<_> = nodes.iter().filter(|n| n.bounds[3] <= button.bounds[1])
            .filter_map(|n| seconds(n.text)).collect();
        let [seconds] = clocks.as_slice() else { return Err("Expected one visible elapsed clock above the timer action".into()); };
        let viewport = Viewport::parse(&nodes)?;
        if viewport.slots.first().is_none_or(|(slot, _)| *slot != 1) {
            return Err("Fixture must start at the timer panel above slot 01".into());
        }
        Ok(Self { seconds: *seconds, control: button.bounds, viewport, started, received })
    }

    fn same_position(&self, other: &Self) -> bool {
        near(self.control, other.control) && self.viewport.matches(&other.viewport)
    }

    fn check_phase(&self, after: &Self, state: State) -> Result<(), String> {
        if !self.same_position(after) { return Err("Work timer viewport or action bounds did not return to the common position".into()); }
        let actual = after.seconds.checked_sub(self.seconds).ok_or("Timer elapsed text went backwards")? as u64;
        let min = after.started.saturating_duration_since(self.received).as_secs().saturating_sub(2);
        let max = after.received.saturating_duration_since(self.started).as_secs().saturating_add(2);
        if state == State::Paused && actual != 0 || state == State::Running && (actual == 0 || actual < min || actual > max) {
            return Err(format!("{} elapsed delta {actual}s is outside the observation bracket ({min}..={max}s when running)", state.name()));
        }
        Ok(())
    }
}

struct Metrics {
    workload_ms: u128, frames: u32, janky: u32, android_p90_ms: Option<u32>,
    retained: u32, flagged: u32, missing: u32, p95_us: [Option<f64>; 7],
}

fn counter(raw: &str, name: &str) -> Option<u32> {
    raw.lines().find_map(|line| line.trim().strip_prefix(name)?.trim()
        .split(|ch: char| !ch.is_ascii_digit()).next()?.parse().ok())
}
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.split_ascii_whitespace().find_map(|v| v.split_once('=').filter(|(k, _)| *k == key).map(|(_, v)| v))
}

impl Metrics {
    fn parse(raw: &str, workload_ms: u128) -> Result<Self, String> {
        let frames = counter(raw, "Total frames rendered:").ok_or("Missing Android total frame counter")?;
        let janky = counter(raw, "Janky frames:").ok_or("Missing Android jank frame counter")?;
        if janky > frames { return Err("Impossible Android jank count".into()); }
        let report = android_frame_timings::Samples::parse(raw).report();
        let first = report.lines().next().ok_or("Missing raw-ring diagnostic header")?;
        let number = |key| field(first, key).and_then(|s| s.parse::<u32>().ok()).ok_or_else(|| format!("Missing ring {key}"));
        let retained = number("retained_rows")?;
        let flagged = number("flagged")?;
        let missing = number("missing_frame_duration")?;
        if frames == 0 && retained != 0 { return Err("Raw rows retained after a zero-frame reset window".into()); }
        let p95_us = STAGES.map(|stage| report.lines().find(|line| line.split_ascii_whitespace().next() == Some(stage))
            .and_then(|line| field(line, "p95_us"))
            .and_then(|s| s.parse::<f64>().ok()).filter(|n| n.is_finite() && *n >= 0.0));
        let android_p90_ms = if frames == 0 { None } else {
            Some(counter(raw, "90th percentile:").ok_or("Missing Android p90 counter")?)
        };
        Ok(Self { workload_ms, frames, janky, android_p90_ms, retained, flagged, missing, p95_us })
    }

    fn cells(&self) -> String {
        let status = if self.frames == 0 { "no_sample" }
            else if self.p95_us[0].is_none() || self.missing != 0 || self.retained != self.frames { "partial_ring" }
            else { "sampled" };
        let values: Vec<_> = self.p95_us.iter().map(|value| value.map(|v| format!("{v:.3}")).unwrap_or_default()).collect();
        format!("{status},{},{},{},{},{},{},{},{}", self.workload_ms, self.frames, self.janky,
            self.android_p90_ms.map(|n| n.to_string()).unwrap_or_default(), self.retained,
            self.flagged, self.missing, values.join(","))
    }
}

#[derive(Debug, Eq, PartialEq)]
struct Identity {
    version: String, apk_sha: String, api: String, fingerprint: String, gles: String,
    process: String, size: String, density: String, locale: String, animation_scales: [String; 3],
}

impl Identity {
    fn read(device: &Device<'_>, version: &str, digest: &str) -> Result<Self, String> {
        if device.shell(&["getprop", "ro.kernel.qemu"])? != "1" && device.shell(&["getprop", "ro.boot.qemu"])? != "1" {
            return Err("Only a disposable emulator is allowed".into());
        }
        let api = device.shell(&["getprop", "ro.build.version.sdk"])?;
        if !matches!(api.as_str(), "35" | "36") { return Err("Expected an API 35/36 test emulator".into()); }
        let versions = device.shell(&["dumpsys", "package", PACKAGE])?;
        let installed = versions.lines().find_map(|line| line.trim().strip_prefix("versionName="))
            .ok_or("No installed TenRate version")?;
        if installed != version { return Err(format!("Installed TenRate is {installed}, expected {version}")); }
        let paths = device.shell(&["pm", "path", PACKAGE])?;
        let mut entries = paths.lines();
        let base = entries.next().and_then(|s| s.strip_prefix("package:")).ok_or("No installed TenRate APK")?;
        if entries.next().is_some() || !base.starts_with("/data/app/") || !base.ends_with("/base.apk")
            || !base.bytes().all(|b| b.is_ascii_alphanumeric() || b"/.=+_-~".contains(&b)) {
            return Err("Expected exactly one safe, universal installed APK path".into());
        }
        let sum = device.shell(&["sha256sum", base])?;
        let apk_sha = sum.split_ascii_whitespace().next().ok_or("No installed APK digest")?;
        if apk_sha != digest { return Err("Installed APK SHA-256 does not match the signed artifact digest".into()); }
        let sf = device.shell(&["dumpsys", "SurfaceFlinger"])?;
        let gles = sf.lines().find_map(|line| line.trim().strip_prefix("GLES:"))
            .map(str::trim).filter(|s| !s.is_empty()).ok_or("Missing emulator graphics backend")?.to_owned();
        let mut animation_scales = [String::new(), String::new(), String::new()];
        for (name, value) in SCALES.into_iter().zip(&mut animation_scales) {
            *value = device.shell(&["settings", "get", "global", name])?;
            if value.parse::<f32>() != Ok(1.0) { return Err(format!("Expected animation scale 1.0: {name}")); }
        }
        let locale = device.shell(&["cmd", "locale", "get-app-locales", PACKAGE, "--user", "0"])?;
        if locale != format!("Locales for {PACKAGE} for user 0 are [zh-CN]") { return Err("Expected the disposable work timer to use the zh-CN fixture locale".into()); }
        let process = device.shell(&["pidof", PACKAGE])?;
        if process.is_empty() || !process.bytes().all(|b| b.is_ascii_digit()) { return Err("Expected one foreground timer app process".into()); }
        Ok(Self { version: installed.to_owned(), apk_sha: apk_sha.into(), api,
            fingerprint: device.shell(&["getprop", "ro.build.fingerprint"])?, gles, process,
            size: device.shell(&["wm", "size"])?, density: device.shell(&["wm", "density"])?, locale, animation_scales })
    }

    fn metadata(&self, serial: &str, commit: &str) -> String {
        let line = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        [
            ["source_commit", commit], ["app_version", &self.version], ["installed_apk_sha256", &self.apk_sha],
            ["emulator_serial", serial], ["android_api", &self.api], ["android_fingerprint", &self.fingerprint],
            ["gles_backend", &self.gles], ["app_pid", &self.process], ["wm_size", &self.size], ["wm_density", &self.density],
            [SCALES[0], &self.animation_scales[0]], [SCALES[1], &self.animation_scales[1]], [SCALES[2], &self.animation_scales[2]],
            ["app_locale_receipt", &self.locale], ["timer_mode", "Work"],
            ["position_tolerance_px", "12"], ["stationary_seconds", "10"],
            ["scroll_timer_visibility", "starts visible; no live timer/viewport read during gesture"],
            ["measured_scroll", "2 swipes at 440ms from y78pct to y18pct, 950ms settle after each swipe"],
            ["acceptance_verdict", "not_applicable"],
        ].iter().map(|[key, value]| format!("{key}\t{}\n", line(value))).collect()
    }
}

fn probe(device: &Device<'_>, root: &Path, commit: &str, version: &str, apk_sha: &str, fresh: bool) -> Result<(), String> {
    let identity = Identity::read(device, version, apk_sha)?;
    fs::write(root.join("identity.tsv"), identity.metadata(device.serial, commit)).map_err(|e| e.to_string())?;
    if fresh { android_timer_trace::start_fixture(device, version)?; }
    let top = device.top(State::Running)?;
    let mut comparable = true;
    let mut state = State::Running;
    let mut scroll_anchor: Option<Viewport> = None;
    let mut rows = String::from("trial,state,viewport,elapsed_before_s,elapsed_restored_s,slots_before,slots_at_end,slots_restored,sample_status,workload_ms,android_frames,android_janky,android_p90_ms,retained_rows,flagged_rows,missing_frame_times");
    for stage in STAGES { rows.push_str(&format!(",{stage}_p95_us")); }
    rows.push('\n');
    // State order and movement order are reversed in the second trial to reduce order bias.
    for (trial, states, movement) in [
        (1, [State::Running, State::Paused], [false, true]),
        (2, [State::Paused, State::Running], [true, false]),
    ] {
        for next in states {
            device.switch(state, next)?;
            state = next;
            for scroll in movement {
                let before = device.top(state)?;
                if !top.same_position(&before) { return Err("Trial differs from the common top anchor".into()); }
                let viewport = if scroll { "scroll" } else { "stationary" };
                let name = format!("{trial}_{}_{viewport}", state.name());
                let raw = root.join(format!("{name}_gfxinfo.txt"));
                let metrics = device.collect(&raw, || {
                    if scroll { device.swipe(before.viewport.window, true, 2) }
                    else { sleep(STATIONARY); Ok(()) }
                })?;
                // Reaching the board and restoring the actual action are measured
                // by fresh XML outside the frame window, not by coordinates alone.
                let scrolled = if scroll {
                    let moved = Viewport::scrolled(&device.tree()?)?;
                    if moved.window != before.viewport.window
                        || scroll_anchor.as_ref().is_some_and(|expected| !expected.matches(&moved)) {
                        // Preserve every raw observation, but withhold the paired report.
                        comparable = false;
                    }
                    device.swipe(before.viewport.window, false, 3)?;
                    if scroll_anchor.is_none() { scroll_anchor = Some(moved.clone()); }
                    Some(moved)
                } else { None };
                let after = device.top(state)?;
                before.check_phase(&after, state)?;
                let end = scrolled.as_ref().unwrap_or(&after.viewport);
                if fresh && ((metrics.frames == 0 && (scroll || state == State::Running))
                    || metrics.retained != metrics.frames || metrics.missing != 0) {
                    comparable = false;
                }
                rows.push_str(&format!("{trial},{},{viewport},{},{},{},{},{},{}\n", state.name(),
                    before.seconds, after.seconds, before.viewport.anchor(), end.anchor(), after.viewport.anchor(), metrics.cells()));
                fs::write(root.join("observations_unverified.csv"), &rows).map_err(|e| e.to_string())?;
            }
        }
    }
    if Identity::read(device, version, apk_sha)? != identity { return Err("Device, app process, or run identity changed while sampling".into()); }
    if comparable {
        fs::rename(root.join("observations_unverified.csv"), root.join("windows.csv")).map_err(|e| e.to_string())?;
    }
    // Only after the untraced crossover has finished. Do not include these rows
    // in the timing comparison, even if their trace passes the integrity check.
    if fresh {
        android_timer_trace::record_pair(device, &identity, root, &top)?;
    }
    if !comparable { return Err("Unmatched landing or incomplete frame ring: no controlled A/B result".into()); }
    Ok(())
}

fn hex(s: &str, width: usize) -> bool {
    s.len() == width && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn launch(args: &[String]) -> Result<(), String> {
    let fresh = args.first().is_some_and(|s| s == "--ci-fresh-trace");
    let [serial, commit, version, apk_sha, out] = &args[usize::from(fresh)..] else {
        return Err("Usage: timer-frame-experiment [--ci-fresh-trace] emulator-N COMMIT40 VERSION SIGNED_APK_SHA256 NEW_EVIDENCE_DIR".into());
    };
    if !serial.strip_prefix("emulator-").is_some_and(|port| port.parse::<u16>().is_ok())
        || !hex(commit, 40) || !hex(apk_sha, 64) || version.is_empty() || !version.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err("Expected an explicit emulator serial, lowercase hashes, and an Android version".into());
    }
    let root = PathBuf::from(out);
    fs::create_dir(&root).map_err(|e| format!("Create new evidence directory: {e}"))?;
    let device = Device { serial, xml_path: format!("/sdcard/tenrate-timer-diagnostic-{}.xml", std::process::id()) };
    let result = probe(&device, &root, commit, version, apk_sha, fresh);
    if let Err(error) = &result { let _ = fs::write(root.join("experiment_incomplete.txt"), error); }
    result
}

fn main() {
    if let Err(error) = launch(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("Diagnostic unavailable: {error}");
        std::process::exit(2);
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: &str = "bounds=\"[0,0][1080,2400]\"";
    fn node(attrs: &str, bounds: &str) -> String {
        format!("<node package=\"{PACKAGE}\" enabled=\"true\" {bounds} {attrs}/>")
    }
    fn top(state: State, elapsed: &str, work: bool) -> String {
        let clock = node(&format!("text=\"{elapsed}\""), "bounds=\"[563,987][727,1024]\"");
        let work = node(&format!("resource-id=\"{WORK}\" checked=\"{work}\""), "bounds=\"[517,699][664,825]\"");
        let button = node(&format!("resource-id=\"{}\"", state.control()), "bounds=\"[137,1090][524,1227]\"");
        let slot = node("content-desc=\"任务 01 时钟\"", "bounds=\"[186,2305][375,2337]\"");
        format!("<hierarchy>{}{work}{clock}{button}{slot}</hierarchy>", node("", WINDOW))
    }
    fn moved(slot_3_y: i32) -> String {
        let mut children = node("", WINDOW);
        for (id, y) in [(3, slot_3_y), (4, slot_3_y), (5, 2045), (6, 2045)] {
            children.push_str(&node(&format!("content-desc=\"任务 {id:02} 时钟\""),
                &format!("bounds=\"[186,{y}][375,{}]\"", y+25)));
        }
        format!("<hierarchy>{children}</hierarchy>")
    }

    #[test]
    fn paused_static_zero_draws_is_no_sample_not_zero_latency() {
        let m = Metrics::parse("Total frames rendered: 0\nJanky frames: 0 (0%)\n90th percentile: 0ms\n", 10_000).unwrap();
        assert!(m.android_p90_ms.is_none() && m.p95_us.iter().all(Option::is_none));
        let cells = m.cells();
        assert_eq!(cells.split(',').take(8).collect::<Vec<_>>(),
            ["no_sample", "10000", "0", "0", "", "0", "0", "0"]);
    }

    #[test]
    fn android_percentile_and_raw_ring_remain_independent() {
        let raw = "Total frames rendered: 120\nJanky frames: 80 (66.7%)\n90th percentile: 150ms\n\
            ---PROFILEDATA---\nFlags,IntendedVsync,FrameCompleted,SyncQueued,SyncStart,SwapBuffers,SwapBuffersCompleted,\n\
            0,1000,18001000,3000,12000,13000,30000,\n---PROFILEDATA---";
        let m = Metrics::parse(raw, 3100).unwrap();
        assert_eq!(m.android_p90_ms, Some(150));
        assert_eq!(m.p95_us[0], Some(18000.0));
        assert_eq!(m.p95_us[2], Some(9.0));
        assert_eq!(m.p95_us[5], Some(17.0));
        assert!(m.cells().starts_with("partial_ring,3100,120,80,150,1,0,0,"));
        assert!(Metrics::parse(&raw.replace("rendered: 120", "rendered: 0"), 3100).is_err());
    }

    #[test]
    fn same_work_mode_action_and_elapsed_bracket_are_required() {
        let now = Instant::now();
        let read = |state, text, work, wait| Reading::parse(&top(state, text, work), state,
            now + Duration::from_secs(wait), now + Duration::from_secs(wait + 1));
        let before = read(State::Running, "00:10:24", true, 0).unwrap();
        assert!(before.check_phase(&read(State::Running, "00:10:34", true, 10).unwrap(), State::Running).is_ok());
        assert!(before.check_phase(&read(State::Running, "00:10:25", true, 10).unwrap(), State::Running).is_err());
        assert!(before.check_phase(&read(State::Running, "00:10:59", true, 10).unwrap(), State::Running).is_err());
        let paused = read(State::Paused, "00:10:24", true, 10).unwrap();
        assert!(paused.check_phase(&read(State::Paused, "00:10:24", true, 20).unwrap(), State::Paused).is_ok());
        assert!(paused.check_phase(&read(State::Paused, "00:10:25", true, 20).unwrap(), State::Paused).is_err());
        assert!(read(State::Running, "00:10:24", false, 0).is_err());
        assert!(Reading::parse(&top(State::Running, "00:10:24", true), State::Paused, now, now).is_err());
    }

    #[test]
    fn scroll_must_pass_the_controls_and_match_landed_slot_geometry() {
        let resting = Viewport::scrolled(&moved(975)).unwrap();
        assert!(resting.matches(&Viewport::scrolled(&moved(980)).unwrap()));
        assert!(!resting.matches(&Viewport::scrolled(&moved(997)).unwrap()));
        assert!(Viewport::scrolled(&top(State::Paused, "00:10:24", true)).is_err());
        assert!(Viewport::scrolled(&moved(975).replace("任务 04 时钟", "任务 07 时钟")).is_err());
    }

    #[test]
    fn direct_device_serials_are_rejected_before_any_file_or_adb_action() {
        let args = ["deviceABC".into(), "a".repeat(40), "3.0.3.74".into(), "b".repeat(64), "never-created".into()];
        assert!(launch(&args).unwrap_err().contains("explicit emulator serial"));
    }
}
