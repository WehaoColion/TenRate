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
    let output = Command::new("gh").args(["api", &reference, "--jq", ".object.sha"])
        .output().map_err(|error| error.to_string())?;
    if !output.status.success() || String::from_utf8_lossy(&output.stdout).trim() != commit {
        return Err(format!("Candidate tag {tag} does not resolve to the exact build commit; never reuse or overwrite it"));
    }
    Ok(())
}

fn main() {
    if let Err(error) = publish() {
        eprintln!("Candidate publication failed: {error}");
        std::process::exit(1);
    }
}
