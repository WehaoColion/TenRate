//! Opt-in, post-gate directory A/B on the same disposable hosted emulator.
//! This executable never runs the gate, edits its artifacts, or decides acceptance.
#[allow(dead_code)]
mod android_board_adb;
mod android_directory_evidence;
mod android_directory_layer_trace;
#[allow(dead_code)]
mod android_frame_timings;
#[allow(dead_code)]
mod android_fresh_hierarchy;
mod android_knowledge_motion_replay;
mod android_owner_buffer_proof;
#[allow(dead_code)]
#[path = "../native/gridtimer_native/src/android_release_identity.rs"]
mod android_release_identity;

use std::{env, fs, path::{Path, PathBuf}, process::Command, thread::sleep, time::Duration};

const APP: &str = "com.ofairyo.gridtimer";
use android_knowledge_motion_replay::FOLDER;
const AVD: &str = "test"; // The existing Android emulator action's disposable default.
const NATIVE: Size = Size(1080, 2400);
const LOW: Size = Size(720, 1600);
const ARM: &str = "display-restore-required";
const SCALES: [&str; 3] = ["window_animation_scale", "transition_animation_scale", "animator_duration_scale"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Size(u32, u32);
impl std::fmt::Display for Size {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}x{}", self.0, self.1) }
}
impl Size {
    fn parse(s: &str) -> Option<Self> {
        let (w, h) = s.split_once('x')?;
        Some(Self(w.parse().ok()?, h.parse().ok()?))
    }
    fn two_thirds_of(self, native: Self) -> bool {
        self.0 < native.0 && self.1 < native.1 &&
            (i64::from(self.0) * 3 - i64::from(native.0) * 2).abs() <= 12 &&
            (i64::from(self.1) * 3 - i64::from(native.1) * 2).abs() <= 24
    }
}

struct Device<'a>(&'a str);
impl Device<'_> {
    fn output(&self, args: &[&str]) -> Result<std::process::Output, String> {
        let mut a = vec!["-s", self.0];
        a.extend_from_slice(args);
        android_board_adb::output("directory diagnostic (unscored)", &a)
    }
    fn command(&self, args: &[&str]) -> Result<String, String> {
        self.output(args).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
    }
    fn shell(&self, args: &[&str]) -> Result<String, String> {
        let mut a = vec!["shell"]; a.extend_from_slice(args); self.command(&a)
    }
    fn boot(&self) -> Result<String, String> {
        let id = self.shell(&["cat", "/proc/sys/kernel/random/boot_id"])?;
        if valid_boot(&id) { Ok(id) }
        else { Err("Missing disposable emulator boot identity".into()) }
    }
    fn display_command(&self, boot: &str, wm_command: &str) -> Result<(), String> {
        if !valid_boot(boot) { return Err("Invalid cleanup/target boot ID".into()); }
        // The guard lives in the same guest shell as wm. A USB/ADB transport
        // reconnect cannot accidentally apply a pending write to a new boot.
        let command = format!("test \"$(cat /proc/sys/kernel/random/boot_id)\" = {boot} && {wm_command}");
        self.shell(&[&command]).map(|_| ())
    }
    fn disposable(&self) -> Result<(), String> {
        if !self.0.strip_prefix("emulator-").is_some_and(|n| n.parse::<u16>().is_ok()) ||
            self.command(&["emu", "avd", "name"])?.lines().next() != Some(AVD) ||
            (self.shell(&["getprop", "ro.kernel.qemu"])? != "1" && self.shell(&["getprop", "ro.boot.qemu"])? != "1") {
            return Err("Expected the named disposable Android emulator from the hosted motion job".into());
        }
        Ok(())
    }
    fn tree(&self) -> Result<String, String> {
        android_fresh_hierarchy::fresh_hierarchy_while(|args| self.command(args),
            &format!("/sdcard/directory-diagnostic-{}.xml", std::process::id()), 4,
            |e| !android_board_adb::is_terminal(e))
    }
    fn route(&self, target: bool) -> Result<Route, String> {
        Route::parse(&self.tree()?, target)
    }
    fn tap(&self, row: Rect) -> Result<(), String> {
        let (x, y) = row.center();
        self.shell(&["input", "tap", &x, &y])?;
        sleep(Duration::from_millis(900));
        Ok(())
    }
    fn back(&self) -> Result<(), String> {
        self.shell(&["input", "keyevent", "4"])?;
        sleep(Duration::from_millis(900));
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Display { physical: Size, density: u32, size_override: Option<Size>, density_override: Option<u32> }
impl Display {
    fn parse(size: &str, density: &str) -> Result<Self, String> {
        fn field<'a>(s: &'a str, name: &str) -> Option<&'a str> {
            s.lines().find_map(|line| line.trim().strip_prefix(name).map(str::trim))
        }
        let physical = field(size, "Physical size:").and_then(Size::parse).ok_or("Missing physical display size")?;
        let density_physical: u32 = field(density, "Physical density:").and_then(|s| s.parse().ok())
            .filter(|d| (160..=800).contains(d)).ok_or("Missing physical display density")?;
        let size_override = field(size, "Override size:").map(|s| Size::parse(s).ok_or("Invalid size override")).transpose()?;
        let density_override = field(density, "Override density:").map(|s| s.parse().map_err(|_| "Invalid density override")).transpose()?;
        Ok(Self { physical, density: density_physical, size_override, density_override })
    }
    fn read(d: &Device<'_>) -> Result<Self, String> {
        Self::parse(&d.shell(&["wm", "size"])?, &d.shell(&["wm", "density"])?)
    }
    fn pristine(self) -> bool { self.physical == NATIVE && self.size_override.is_none() && self.density_override.is_none() }
    fn dpi(self) -> u32 { self.density_override.unwrap_or(self.density) }
}

fn restore_display(device: &Device<'_>, boot: &str, expected: Display) -> Result<(), String> {
    // Both resets are always attempted, even if the first failed. Exact
    // readback, not an adb exit code, disarms the outer cleanup.
    for _ in 0..2 {
        if device.boot()? != boot { return Err("Emulator boot changed; refusing display cleanup on the replacement".into()); }
        let _ = device.display_command(boot, "wm size reset");
        let _ = device.display_command(boot, "wm density reset");
        if Display::read(device).is_ok_and(|d| d == expected) && device.boot()? == boot { return Ok(()); }
        sleep(Duration::from_millis(700));
    }
    Err("Did not verify restoration of both native size and density".into())
}

struct Guard<'a> { device: &'a Device<'a>, boot: &'a str, expected: Display, marker: PathBuf, armed: bool }
impl Guard<'_> {
    fn arm(&mut self) -> Result<(), String> {
        // Persist the known no-override baseline before either write.
        fs::write(&self.marker, format!("{} {} {} {}\n", self.device.0, self.boot, self.expected.physical, self.expected.density))
            .map_err(|e| e.to_string())?;
        self.armed = true;
        Ok(())
    }
    fn reduced(&mut self) -> Result<(), String> {
        if !self.armed { self.arm()?; }
        let density = (self.expected.density * 2 + 1) / 3;
        self.device.display_command(self.boot, &format!("wm size {LOW}"))?;
        self.device.display_command(self.boot, &format!("wm density {density}"))?;
        let expected = Display { size_override: Some(LOW), density_override: Some(density), ..self.expected };
        if Display::read(self.device)? != expected { return Err("Reduced size/density did not take effect as a matched pair".into()); }
        Ok(())
    }
    fn restore(&mut self) -> Result<(), String> {
        if !self.armed { return Ok(()); }
        restore_display(self.device, self.boot, self.expected)?;
        fs::remove_file(&self.marker).map_err(|e| e.to_string())?;
        self.armed = false;
        Ok(())
    }
}
impl Drop for Guard<'_> {
    fn drop(&mut self) {
        if let Err(e) = self.restore() { eprintln!("Directory diagnostic cleanup remains armed: {e}"); }
    }
}

#[derive(Clone, Copy, Debug)]
struct Rect([i32; 4]);
impl Rect {
    fn parse(s: &str) -> Option<Self> {
        let values: Vec<i32> = s.split(['[', ']', ',']).filter(|s| !s.is_empty()).map(str::parse)
            .collect::<Result<_, _>>().ok()?;
        let d: [i32; 4] = values.try_into().ok()?;
        (d[2] > d[0] && d[3] > d[1]).then_some(Self(d))
    }
    fn center(self) -> (String, String) {
        let [l, t, r, b] = self.0;
        (((l + r) / 2).to_string(), ((t + b) / 2).to_string())
    }
    fn dp_matches(self, other: Self, this_dpi: u32, other_dpi: u32) -> bool {
        self.0.into_iter().zip(other.0).all(|(a,b)| {
            (i64::from(a)*i64::from(other_dpi) - i64::from(b)*i64::from(this_dpi)).abs() * 160
                <= 4 * i64::from(this_dpi) * i64::from(other_dpi)
        })
    }
}
fn attr<'a>(node: &'a str, attr: &str) -> &'a str {
    let key = format!("{attr}=\"");
    node.strip_prefix(&key).or_else(|| node.split_once(&format!(" {key}")).map(|p| p.1))
        .and_then(|rest| rest.split_once('"')).map_or("", |p| p.0)
}

struct Route { signature: String, anchors: [Rect; 5] }
impl Route {
    fn parse(xml: &str, target: bool) -> Result<Self, String> {
        use android_directory_evidence::{identity_title, native_directory_identity, prove_directory};
        if !prove_directory(xml, target.then_some(FOLDER)) { return Err("Expected the active visible directory".into()); }
        let identities = native_directory_identity(xml).collect::<Vec<_>>();
        let [identity] = identities.as_slice() else { return Err("Need one visible native directory identity".into()); };
        let title = identity_title(identity).ok_or("No valid native title/count")?;
        if (target && title != FOLDER) || (!target && !matches!(title, "全部资料" | "All materials")) {
            return Err("Wrong active native directory route".into());
        }
        if target && !identity.rsplit_once(", ").is_some_and(|(_, count)| count.starts_with("0 ")) {
            return Err("Target is not the disposable empty motion folder".into());
        }
        let anchor = |names: &[&str]| -> Result<Rect, String> {
            let options: Vec<_> = xml.split("<node ").skip(1).filter_map(|s| s.split_once('>').map(|p| p.0))
                .filter(|n| attr(n, "package") == APP)
                .filter(|n| names.contains(&attr(n, "text")) || names.contains(&attr(n, "content-desc")))
                .filter_map(|n| Rect::parse(attr(n, "bounds"))).collect();
            let [rect] = options.as_slice() else { return Err(format!("Need one on-screen diagnostic control: {names:?}")); };
            Ok(*rect)
        };
        Ok(Self { signature: (*identity).to_owned(), anchors: [
            anchor(&["返回", "Back"])?,
            anchor(&["新建子页面", "New subpage"])?,
            anchor(&["新建子文件夹", "New subfolder"])?,
            if target { anchor(&["文件夹设置", "Folder settings"])? } else { anchor(&["知识设置", "Knowledge settings"])? },
            if target { anchor(&[identity])? } else { anchor(&[FOLDER])? },
        ] })
    }
    fn matches(&self, a: u32, other: &Self, b: u32) -> bool {
        self.signature == other.signature && self.anchors.iter().zip(other.anchors).all(|(x,y)| x.dp_matches(y, a, b))
    }
}

fn valid_boot(id: &str) -> bool {
    id.len() == 36 && id.bytes().enumerate().all(|(i, b)|
        if [8, 13, 18, 23].contains(&i) { b == b'-' } else { b.is_ascii_hexdigit() })
}

fn hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
struct Hosted { run: String, attempt: String, commit: String }
impl Hosted {
    fn read() -> Result<Self, String> {
        let val = |name| env::var(name).unwrap_or_default();
        if val("GITHUB_ACTIONS") != "true" || val("RUNNER_ENVIRONMENT") != "github-hosted"
            || !val("GITHUB_REPOSITORY").eq_ignore_ascii_case("WehaoColion/TenRate")
            || val("GITHUB_JOB") != "knowledge-motion-emulator" {
            return Err("Opt-in diagnosis is restricted to the existing GitHub-hosted TenRate motion job".into());
        }
        let (run, attempt, commit) = (val("GITHUB_RUN_ID"), val("GITHUB_RUN_ATTEMPT"), val("GITHUB_SHA"));
        if run.parse::<u64>().is_err() || attempt.parse::<u64>().is_err() || !hex(&commit, 40)
            || option_env!("TENRATE_DIAGNOSTIC_SOURCE") != Some(commit.as_str()) {
            return Err("Missing hosted run / exact diagnostic source identity".into());
        }
        let head = Command::new("git").args(["rev-parse", "HEAD"]).output().map_err(|e| e.to_string())?;
        if !head.status.success() || String::from_utf8_lossy(&head.stdout).trim() != commit {
            return Err("Diagnostic binary, checkout and gate must all have the same source SHA".into());
        }
        Ok(Self { run, attempt, commit })
    }
}

fn verify_gate_device(expected_api: &str, actual_api: &str, gate_boot: &str, actual_boot: &str) -> Result<(), String> {
    if !matches!(expected_api, "35" | "36") {
        return Err("Directory diagnostic requires workflow API 35 or 36".into());
    }
    if actual_api != expected_api {
        return Err(format!("Directory diagnostic expected API {expected_api}, got {actual_api}"));
    }
    if actual_boot != gate_boot {
        return Err("Directory diagnostic boot differs from the scored gate".into());
    }
    Ok(())
}

struct Gate { boot: String, apk: String, api: String, result: u8 }
impl Gate {
    fn read(dir: &Path, hosted: &Hosted, device: &Device<'_>) -> Result<Self, String> {
        let receipt = fs::read_to_string(dir.join("post-gate.exit")).map_err(|e| format!("No completed gate receipt: {e}"))?;
        let fields: Vec<_> = receipt.split_ascii_whitespace().collect();
        let [run, attempt, source, serial, boot, sha, status, api] = fields.as_slice() else {
            return Err("Malformed completed gate receipt".into());
        };
        if *run != hosted.run || *attempt != hosted.attempt || *source != hosted.commit || *serial != device.0 ||
            !hex(sha, 64) {
            return Err("Gate receipt does not match this hosted boot/source/APK".into());
        }
        if env::var("TENRATE_DIRECTORY_EXPECTED_API").ok().as_deref() != Some(*api) {
            return Err("Gate receipt SDK differs from the workflow matrix".into());
        }
        verify_gate_device(api, &device.shell(&["getprop", "ro.build.version.sdk"])?, boot, &device.boot()?)?;
        let result = status.parse::<u8>().map_err(|_| "Malformed gate exit")?;
        let report = fs::read_to_string(dir.join("report.md")).map_err(|e| e.to_string())?;
        let verdict = report.lines().rev().find(|line| !line.is_empty());
        let same_completed_gate = match result {
            0 => verdict == Some("Overall: PASS"),
            1 => verdict == Some("Overall: FAILED / NOT VERIFIED") &&
                 report.contains("Failure: Motion frame budget not met:") && !report.contains("Nested navigation:"),
            _ => false,
        };
        if !same_completed_gate || !dir.join("motion_unrecorded_framestats.txt").is_file()
            || !dir.join("12_root_restored_after_parent_back.xml").is_file() {
            return Err("Stop before any override: the original folder and nested-route gate did not finish".into());
        }
        Ok(Self { boot: (*boot).into(), apk: (*sha).into(), api: (*api).into(), result })
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Identity { version: String, api: String, fingerprint: String, gles: String, uid: u32, pid: String }
impl Identity {
    fn read(device: &Device<'_>, gate: &Gate) -> Result<Self, String> {
        let api = device.shell(&["getprop", "ro.build.version.sdk"])?;
        verify_gate_device(&gate.api, &api, &gate.boot, &device.boot()?)?;
        let version = android_release_identity::installed_version(&device.shell(&["dumpsys", "package", APP])?)?;
        let packages = device.shell(&["cmd", "package", "list", "packages", "-U", "--user", "0", APP])?;
        let uid = packages.lines().find_map(|line| line.strip_prefix("package:com.ofairyo.gridtimer uid:").and_then(|v| v.parse().ok()))
            .filter(|uid| *uid >= 10_000).ok_or("Missing TenRate app UID")?;
        let paths = device.shell(&["pm", "path", APP])?;
        let base = paths.strip_prefix("package:").filter(|p| p.starts_with("/data/app/") && p.ends_with("/base.apk") &&
            p.bytes().all(|b| b.is_ascii_alphanumeric() || b"/.=+_-~".contains(&b))).ok_or("Expected one installed universal base APK")?;
        let sha = device.shell(&["sha256sum", base])?;
        if sha.split_ascii_whitespace().next() != Some(gate.apk.as_str()) {
            return Err("Installed APK differs from the signed artifact recorded by the completed gate".into());
        }
        let sf = device.shell(&["dumpsys", "SurfaceFlinger"])?;
        let gles = sf.lines().find_map(|line| line.trim().strip_prefix("GLES:")).map(str::trim)
            .filter(|s| !s.is_empty()).ok_or("No SurfaceFlinger GLES receipt")?.to_owned();
        for key in SCALES {
            if device.shell(&["settings", "get", "global", key])?.parse::<f32>() != Ok(1.0) {
                return Err(format!("Keep the original animation scale {key}=1.0"));
            }
        }
        let pid = device.shell(&["pidof", APP])?;
        if pid.parse::<u32>().is_err() { return Err("Need one live TenRate process".into()); }
        let fingerprint = device.shell(&["getprop", "ro.build.fingerprint"])?;
        if fingerprint.is_empty() { return Err("Missing device fingerprint".into()); }
        Ok(Self { api, version: version.to_owned(), fingerprint, gles, uid, pid })
    }
    fn buffer(&self, device: &Device<'_>, path: &Path) -> Result<Size, String> {
        let dump = device.output(&["exec-out", "dumpsys", "SurfaceFlinger", "--proto"])?;
        let b = android_owner_buffer_proof::active_window(&dump.stdout, self.uid)?;
        fs::write(path, format!("owner_uid\t{}\nlayer\t{}\nactive_width\t{}\nactive_height\t{}\n",
            self.uid, b.layer, b.width, b.height)).map_err(|e| e.to_string())?;
        Ok(Size(b.width, b.height))
    }
}

fn counter(value: &str, key: &str) -> Result<u32, String> {
    value.lines().find_map(|line| line.trim().strip_prefix(key)?.trim()
        .split(|ch: char| !ch.is_ascii_digit()).next()?.parse().ok()).ok_or_else(|| format!("Missing gfxinfo {key}"))
}

fn sample(device: &Device<'_>, before: &Route, raw: &Path) -> Result<String, String> {
    let (x,y) = before.anchors[4].center();
    device.shell(&["dumpsys", "gfxinfo", APP, "reset"])?;
    android_knowledge_motion_replay::replay(&x, &y, |args| device.command(args).map(|_| ()), sleep)?;
    let timing = device.shell(&["dumpsys", "gfxinfo", APP, "framestats"])?;
    fs::write(raw, &timing).map_err(|e| e.to_string())?;
    Ok(timing)
}

fn experiment(device: &Device<'_>, hosted: &Hosted, gate: &Gate, out: &Path) -> Result<(), String> {
    let identity = Identity::read(device, gate)?;
    let base_display = Display::read(device)?;
    if !base_display.pristine() { return Err("Expected native Pixel 6 display without existing overrides".into()); }
    let root = device.route(false)?;
    let mut guard = Guard { device, boot: &gate.boot, expected: base_display, marker: out.join(ARM), armed: false };
    fs::write(out.join("identity.tsv"), format!(
        "run\t{}\nattempt\t{}\nsource\t{}\nversion\t{}\napk_sha256\t{}\nserial\t{}\navd\t{AVD}\nboot\t{}\napi\t{}\nfingerprint\t{}\ngles\t{}\npid\t{}\nanimation_scales\t1/1/1\noriginal_gate_exit\t{}\nacceptance\tnever\n",
        hosted.run, hosted.attempt, hosted.commit, identity.version, gate.apk, device.0, gate.boot,
        identity.api, identity.fingerprint, identity.gles, identity.pid, gate.result)).map_err(|e| e.to_string())?;
    let result = (|| {
        let mut baseline_buffer = None;
        let mut reduced_buffer = None;
        let mut ref_child: Option<Route> = None;
        let mut table = String::from("trial,condition,logical_size,density,owner_buffer,frames,jank,android_p90_ms\n");
        // Counterbalance the renderer warm-up / host drift without a second AVD.
        for (trial, low) in [(1, false), (2, true), (3, true), (4, false)] {
            if low { guard.reduced()?; } else { guard.restore()?; }
            sleep(Duration::from_millis(1500));
            let display = Display::read(device)?;
            let expected_display = if low { Display { size_override: Some(LOW),
                density_override: Some((base_display.density * 2 + 1) / 3), ..base_display } } else { base_display };
            if display != expected_display { return Err("The requested display condition is not active".into()); }
            let dpi = display.dpi();
            let top = device.route(false)?;
            if !root.matches(base_display.dpi(), &top, dpi) { return Err("Root row/actions differ in logical geometry".into()); }
            // Unmeasured proof and warm-up: a real tap opens the bounded
            // SurfaceView identity and real Back restores the same root.
            device.tap(top.anchors[4])?;
            let opened = device.route(true)?;
            if let Some(expected) = &ref_child {
                if !expected.matches(base_display.dpi(), &opened, dpi) {
                    return Err("Opened folder actions differ in logical geometry".into());
                }
            } else { ref_child = Some(opened); }
            device.back()?;
            let before = device.route(false)?;
            if !root.matches(base_display.dpi(), &before, dpi) { return Err("Unmeasured Back changed the root position".into()); }
            let prefix = format!("{trial}_{}", if low { "low" } else { "native" });
            let buffer = identity.buffer(device, &out.join(format!("{prefix}_before_buffer.tsv")))?;
            let same = if low { &mut reduced_buffer } else { &mut baseline_buffer };
            if same.is_some_and(|b| b != buffer) { return Err("Owner buffer drifted inside one condition".into()); }
            *same = Some(buffer);
            if low && !baseline_buffer.is_some_and(|base| buffer.two_thirds_of(base)) {
                return Err("Logical resize did not produce the expected physical owner-buffer shrink".into());
            }
            let timing = sample(device, &before, &out.join(format!("{prefix}_framestats.txt")))?;
            let after = device.route(true)?;
            if !ref_child.as_ref().is_some_and(|child| child.matches(base_display.dpi(), &after, dpi)) {
                return Err("Timed tap/Back sequence did not return to the same folder and actions".into());
            }
            if Display::read(device)? != expected_display ||
                identity.buffer(device, &out.join(format!("{prefix}_after_buffer.tsv")))? != buffer {
                return Err("Owner buffer changed during the timed sequence".into());
            }
            fs::write(out.join(format!("{prefix}_durations.txt")), android_frame_timings::Samples::parse(&timing).report())
                .map_err(|e| e.to_string())?;
            let frames = counter(&timing, "Total frames rendered:")?;
            let janky = counter(&timing, "Janky frames:")?;
            if frames == 0 || janky > frames { return Err("Missing valid frame sample for the diagnostic, not a gate verdict".into()); }
            let p90 = counter(&timing, "90th percentile:")?;
            table.push_str(&format!("{trial},{},{},{dpi},{buffer},{frames},{janky},{p90}\n",
                if low { "low" } else { "native" }, display.size_override.unwrap_or(display.physical)));
            device.back()?;
            let restored = device.route(false)?;
            if !root.matches(base_display.dpi(), &restored, dpi) { return Err("Final Back did not restore the root and actions".into()); }
        }
        if Identity::read(device, gate)? != identity { return Err("Device, GLES, animation or app identity changed during the experiment".into()); }
        Ok(table)
    })();
    let restore = guard.restore();
    match (result, restore) {
        (Ok(table), Ok(())) => {
            // Preserve the complete untraced comparison before any optional instrumentation.
            fs::write(out.join("unscored-comparison.csv"), table).map_err(|e| e.to_string())?;
            if let Err(e) = android_directory_layer_trace::collect(device, hosted, gate, out) {
                let _ = fs::write(out.join("native-layer-trace-incomplete.txt"), &e);
                eprintln!("Unscored native layer trace incomplete: {e}");
            }
            Ok(())
        },
        (Err(e), Ok(())) | (Ok(_), Err(e)) => Err(e),
        (Err(e), Err(restore)) => Err(format!("{e}; display restoration also unverified: {restore}")),
    }
}

fn restore_only(device: &Device<'_>, out: &Path) -> Result<(), String> {
    let marker = out.join(ARM);
    let data = match fs::read_to_string(&marker) {
        Ok(value) => value,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    let fields: Vec<_> = data.split_ascii_whitespace().collect();
    let [serial, boot, size, density] = fields.as_slice() else { return Err("Invalid cleanup marker".into()); };
    if *serial != device.0 || Size::parse(size) != Some(NATIVE) { return Err("Cleanup marker is for another display".into()); }
    device.disposable()?;
    let expected = Display { physical: NATIVE, density: density.parse().map_err(|_| "Invalid cleanup density")?,
        size_override: None, density_override: None };
    restore_display(device, boot, expected)?;
    fs::remove_file(marker).map_err(|e| e.to_string())
}

fn run(args: &[String]) -> Result<(), String> {
    let hosted = Hosted::read()?;
    let [mode, serial, p, out] = args else {
        return Err("Usage: directory-buffer-experiment sample SERIAL GATE_EVIDENCE_DIR NEW_OUT_DIR; cleanup SERIAL -- OUT_DIR".into());
    };
    let device = Device(serial);
    let out = Path::new(out);
    if mode == "cleanup" && p == "--" { return restore_only(&device, out); }
    if mode != "sample" { return Err("Expected explicit sample mode".into()); }
    device.disposable()?;
    let gate_dir = Path::new(p).canonicalize().map_err(|e| e.to_string())?;
    if out.file_name().is_none() || out.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")).canonicalize().map_err(|e| e.to_string())?.starts_with(&gate_dir) {
        return Err("Keep experiment artifacts outside the original gate directory".into());
    }
    let gate = Gate::read(&gate_dir, &hosted, &device)?;
    fs::create_dir(out).map_err(|e| format!("Create new unscored output directory: {e}"))?;
    let result = experiment(&device, &hosted, &gate, out);
    if let Err(e) = &result { let _ = fs::write(out.join("unscored-incomplete.txt"), e); }
    result
}

fn main() {
    if let Err(e) = run(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("Directory diagnostic (no gate verdict): {e}");
        std::process::exit(2);
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workflow_sdk_and_original_boot_are_required_together() {
        for api in ["35", "36"] {
            assert!(verify_gate_device(api, api, "original", "original").is_ok());
            assert!(verify_gate_device(api, api, "original", "new").is_err());
        }
        assert!(verify_gate_device("35", "36", "original", "original").is_err());
        assert!(verify_gate_device("36", "35", "original", "original").is_err());
        assert!(verify_gate_device("34", "34", "original", "original").is_err());
        assert!(verify_gate_device("", "35", "original", "original").is_err());
    }

    #[test]
    fn native_or_known_pair_is_not_inferred_from_wm_physical_size() {
        let native = Display::parse("Physical size: 1080x2400", "Physical density: 420").unwrap();
        assert!(native.pristine());
        let forced = Display::parse("Physical size: 1080x2400\nOverride size: 720x1600",
            "Physical density: 420\nOverride density: 280").unwrap();
        assert!(!forced.pristine());
        assert_eq!(forced.size_override, Some(LOW));
        assert_eq!(forced.dpi(), 280);
        assert!(Size(720, 1588).two_thirds_of(Size(1080, 2382)));
        assert!(!NATIVE.two_thirds_of(NATIVE)); // A WM override alone cannot make the pair worthy.
        assert!(!Size(720, 2400).two_thirds_of(NATIVE));
        assert!(Display::parse("Physical size: 1080x2400\nOverride size: bad", "Physical density: 420").is_err());
    }

    #[test]
    fn control_bounds_must_match_in_dp_after_density_change() {
        let baseline = Rect([72, 168, 156, 216]);
        assert!(baseline.dp_matches(Rect([48, 112, 104, 144]), 420, 280));
        assert!(!baseline.dp_matches(Rect([48, 124, 104, 144]), 420, 280));
    }

    fn folder(target: bool) -> String {
        let identity = if target { format!("{FOLDER}, 0 items") } else { "All materials, 2 items".to_owned() };
        let settings = if target { "Folder settings" } else { "Knowledge settings" };
        let passive = format!(r#"<node class="androidx.compose.ui.viewinterop.ViewFactoryHolder" package="{APP}" bounds="[74,312][1006,433]"><node text="" class="android.view.View" package="{APP}" content-desc="{identity}" enabled="true" clickable="false" bounds="[74,312][1006,433]"/></node>"#);
        let action = |label, bounds| format!(r#"<node text="{label}" package="{APP}" bounds="{bounds}"/>"#);
        format!("<hierarchy>{passive}{}{}{}{}{}</hierarchy>", action("Back", "[71,167][156,217]"),
            action("New subpage", "[187,538][417,588]"), action("New subfolder", "[654,538][902,588]"),
            action(settings, "[330,634][753,760]"),
            if target { String::new() } else { action(FOLDER, "[205,1075][658,1124]") })
    }

    #[test]
    fn same_exact_native_folder_and_actions_are_required() {
        assert!(Route::parse(&folder(false), false).is_ok());
        assert!(Route::parse(&folder(true), true).is_ok());
        assert!(Route::parse(&folder(false), true).is_err());
        assert!(Route::parse(&folder(true), false).is_err());
        assert!(Route::parse(&folder(true).replace("0 items", "1 item"), true).is_err());
        assert!(Route::parse(&folder(true).replace("ViewFactoryHolder", "View"), true).is_err());
    }
}
