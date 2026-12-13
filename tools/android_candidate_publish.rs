// v3.0.2.33 - Share release identity and visible navigation evidence.
// v3.0 - Permit exact two-part Android 3.0 version labels in immutable candidates.
// Publish a signed Android candidate to a commit-scoped immutable prerelease.
// This prevents later CI runs for the same Android version from replacing
// artifacts that were signed and published by an earlier commit.
use std::{env, fs, path::{Path, PathBuf}, process::{Command, Output}};
#[allow(dead_code)]
#[path = "../native/gridtimer_native/src/android_release_identity.rs"]
mod android_release_identity;
use android_release_identity::{ANDROID_RELEASE, ANDROID_APP_VERSION};

fn gh(repo: &str, args: &[&str]) -> Result<Output, String> {
    Command::new("gh")
        .args(args)
        .arg("--repo")
        .arg(repo)
        .output()
        .map_err(|e| format!("gh {args:?}: {e}"))
}

fn checked(repo: &str, args: &[&str]) -> Result<Output, String> {
    let output = gh(repo, args)?;
    if !output.status.success() {
        return Err(format!(
            "gh {args:?}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(output)
}

fn only_apk(folder: &Path) -> Result<PathBuf, String> {
    let mut files = fs::read_dir(folder)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "apk"))
        .collect::<Vec<_>>();
    if files.len() != 1 {
        return Err(format!("expected one signed APK, found {}", files.len()));
    }
    Ok(files.remove(0))
}

fn api(path: &str, fields: &str) -> Result<String, String> {
    let output = Command::new("gh").args(["api", path, "--jq", fields])
        .output().map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!("Cannot verify {path}: {}", String::from_utf8_lossy(&output.stderr)));
    }
    String::from_utf8(output.stdout).map_err(|e| e.to_string())
}

// The Android workflow runs on push. Windows runs independently on the PR.
// Only the latest execution for this exact head can authorize publication.
fn windows_run(commit: &str, record: &str) -> Result<u64, String> {
    let fields: Vec<_> = record.trim().split('\t').collect();
    match fields.as_slice() {
        [id, sha, "completed", "success"] if *sha == commit =>
            id.parse().map_err(|_| "Invalid Windows run id".into()),
        _ => Err(format!("No successful Windows PR run for {commit}. Check Windows parity before retrying publication.")),
    }
}

fn require_windows(repo: &str, commit: &str) -> Result<(), String> {
    let root = format!("repos/{repo}/actions");
    let run = windows_run(commit, &api(
        &format!("{root}/workflows/windows-parity.yml/runs?event=pull_request&head_sha={commit}&per_page=1"),
        ".workflow_runs[] | [.id, .head_sha, .status, .conclusion] | @tsv",
    )?)?;
    let steps = api(&format!("{root}/runs/{run}/jobs?filter=latest&per_page=100"),
        r#".jobs[] | select(.name == "Desktop build and regression" and .conclusion == "success") | .steps[] | select(.conclusion == "success") | .name"#)?;
    for step in ["Launch real Windows GUI and inspect captures", "Upload native Windows GUI screenshots",
        "Test Windows client", "Test shared core"] {
        if !steps.lines().any(|line| line == step) {
            return Err(format!("Windows run {run} lacks successful step {step}"));
        }
    }
    let artifact = api(&format!("{root}/runs/{run}/artifacts?per_page=100"),
        r#".artifacts[] | select(.name == "TenRate-Windows-native-visual" and .expired == false and .size_in_bytes > 0) | .id"#)?;
    artifact.trim().parse::<u64>().map_err(|_| format!("Missing or ambiguous Windows captures for run {run}"))?;
    println!("Verified Windows native checks for {commit} at https://github.com/{repo}/actions/runs/{run}");
    Ok(())
}

fn publish() -> Result<(), String> {
    let repo = env::var("GITHUB_REPOSITORY").map_err(|e| e.to_string())?;
    let commit = env::var("GITHUB_SHA").map_err(|e| e.to_string())?;
    if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("invalid Git commit id".into());
    }
    let apk = only_apk(Path::new("package"))?;
    let filename = apk.file_name().and_then(|name| name.to_str()).ok_or("APK filename not UTF-8")?;
    let version = filename.strip_prefix("tenfold_v")
        .and_then(|rest| rest.strip_suffix(".apk"))
        .ok_or("unexpected APK filename")?;
    if version != ANDROID_APP_VERSION {
        return Err(format!("APK filename does not match app/build.gradle: expected tenfold_v{ANDROID_APP_VERSION}.apk; use the exact build artifact"));
    }
    let checksum = apk.with_file_name(format!("{filename}.sha256"));
    let checksum_text = fs::read_to_string(&checksum).map_err(|e| e.to_string())?;
    let digest_out = Command::new("sha256sum").arg(&apk).output().map_err(|e| e.to_string())?;
    if !digest_out.status.success() { return Err("sha256sum failed".into()); }
    let digest_text = String::from_utf8(digest_out.stdout).map_err(|e| e.to_string())?;
    let digest = digest_text.split_whitespace().next().ok_or("missing computed checksum")?;
    let expected = checksum_text.split_whitespace().collect::<Vec<_>>();
    if expected != [digest, filename] { return Err("APK checksum mismatch".into()); }

    require_windows(&repo, &commit)?;
    let tag = ANDROID_RELEASE.candidate_tag(&commit)?;
    let old = gh(&repo, &["release", "view", &tag, "--json", "tagName"])?;
    if old.status.success() {
        let previous = Path::new("previous");
        fs::create_dir_all(previous).map_err(|e| e.to_string())?;
        for file in [&apk, &checksum] {
            let name = file.file_name().and_then(|name| name.to_str()).ok_or("invalid asset name")?;
            checked(&repo, &["release", "download", &tag, "--pattern", name, "--dir", "previous"])?;
            let prior = fs::read(previous.join(name)).map_err(|e| e.to_string())?;
            if prior != fs::read(file).map_err(|e| e.to_string())? {
                return Err(format!("immutable release asset mismatch: {name}"));
            }
        }
        println!("Verified existing immutable candidate {tag} ({digest})");
    } else {
        let err = format!("{}{}", String::from_utf8_lossy(&old.stdout), String::from_utf8_lossy(&old.stderr));
        if !err.to_lowercase().contains("not found") { return Err(err); }
        let title = format!("Android {version} candidate {}", &commit[..12]);
        let notes = format!("Signed candidate APK from commit {commit}. SHA256: {digest}. The required emulator jobs passed for this build. See the workflow for coverage.");
        checked(&repo, &[
            "release", "create", &tag,
            apk.to_str().ok_or("non-UTF-8 apk path")?,
            checksum.to_str().ok_or("non-UTF-8 checksum path")?,
            "--target", &commit, "--prerelease", "--title", &title, "--notes", &notes
        ])?;
        println!("Published immutable candidate {tag} ({digest})");
    }
    // The API endpoint itself identifies the repository. Do not reuse the
    // release CLI wrapper, whose --repo option is not an option of gh api.
    let reference = format!("repos/{repo}/git/ref/tags/{tag}");
    if api(&reference, ".object.sha")?.trim() != commit {
        return Err(format!("Candidate tag {tag} does not resolve to the exact build commit; never reuse or overwrite it"));
    }
    Ok(())
}

#[test]
fn previous_green_run_and_unfinished_windows_checks_never_authorize_a_candidate() {
    let previous = "e03618b1469b065ef5518a978d78fa432f5f3fc4";
    let green = format!("49129782349\t{previous}\tcompleted\tsuccess\n");
    assert_eq!(windows_run(previous, &green), Ok(49129782349));
    assert!(windows_run("bc9a15231079188f2fd5d5804ab7b3eaab9f2204", &green).is_err());
    for result in ["in_progress\t", "completed\tfailure", "completed\tskipped"] {
        assert!(windows_run(previous, &format!("49129782349\t{previous}\t{result}")).is_err());
    }
    assert!(windows_run(previous, "").is_err());
}

fn main() {
    if let Err(error) = publish() {
        eprintln!("Candidate publication failed: {error}");
        std::process::exit(1);
    }
}
