//! Android scratch files only. A chooser is not a completion signal. In this
//! app the FileProvider grants READ only, never persistable access. Reboot is
//! the conservative boundary for *retired* grants, not app/process restart.
//! No index entry is ever created for a still-current diagnostic or SAF output.
use std::fs::{self, Metadata, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::{Mutex, Once};
use std::time::{Duration, SystemTime};

const RELEASED: &str = ".tenfold_released_exports_v1";
const GRACE: Duration = Duration::from_secs(24 * 60 * 60);
const SOFT_BYTES: u64 = 128 * 1024 * 1024;
static LOCK: Mutex<()> = Mutex::new(());
static BEFORE_FIRST_DECODER: Once = Once::new();
static BEFORE_FIRST_VALID_BOOT: Once = Once::new();

fn direct_dir(dir: &Path) -> bool {
    dir.is_absolute()
        && fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir())
        && fs::canonicalize(dir).is_ok_and(|real| real == dir)
}

fn single_file(path: &Path) -> Option<Metadata> {
    fs::symlink_metadata(path)
        .ok()
        .filter(|m| m.is_file() && m.nlink() == 1)
}

fn identity(meta: &Metadata) -> String {
    format!(
        "{}:{}:{}:{}:{}:{}:{}",
        meta.dev(),
        meta.ino(),
        meta.len(),
        meta.mtime(),
        meta.mtime_nsec(),
        meta.ctime(),
        meta.ctime_nsec()
    )
}

fn numeric(s: &str, max: usize) -> bool {
    !s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_digit())
}

fn generated_export(name: &str) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    let Some((stamp, id)) = stem.rsplit_once('_') else {
        return false;
    };
    if id.len() != 36
        || !id.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            14 => b == b'4',
            19 => matches!(b, b'8' | b'9' | b'a' | b'b'),
            _ => b.is_ascii_hexdigit(),
        })
    {
        return false;
    }
    let Some((day, time)) = stamp.rsplit_once('_') else {
        return false;
    };
    let Some((kind, date)) = day.rsplit_once('_') else {
        return false;
    };
    if date.len() != 8 || !numeric(date, 8) || time.len() != 6 || !numeric(time, 6) {
        return false;
    }
    match ext {
        "txt" => kind == "tenfold_log",
        "zip" => {
            kind == "tenfold_data"
                || kind
                    .strip_prefix("tenfold_data_missing_")
                    .is_some_and(|n| numeric(n, 10))
        }
        "json" => kind
            .strip_prefix("finance_backup_v")
            .is_some_and(|version| {
                version.split('.').count() == 4 && version.split('.').all(|n| numeric(n, 10))
            }),
        _ => false,
    }
}

// Keep the index outside FileProvider's exported roots. It contains no payload,
// paths or reader identities, just a release boot and the exact inode stamp.
fn retire(cache: &Path, path: &Path, boot: i32, possible_grant: bool) {
    let root = cache.join("shared_exports");
    if path.parent() != Some(root.as_path()) || !direct_dir(&root) {
        return;
    }
    let Some(name) = path
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|n| generated_export(n))
    else {
        return;
    };
    if path != root.join(name) {
        return;
    }
    let Some(metadata) = single_file(path) else {
        return;
    };
    let index = cache.join(RELEASED);
    let marker = index.join(name);
    if !possible_grant {
        // Fresh unique file from this invocation only. Never undo a prior
        // grant record even if a caller later supplies an incorrect flag.
        if matches!(index.try_exists(), Ok(false))
            || (direct_dir(&index) && matches!(marker.try_exists(), Ok(false)))
        {
            unlink_matching(path, &identity(&metadata));
        }
        return;
    }
    if boot < 0 {
        return;
    }
    let _ = fs::create_dir(&index);
    if !direct_dir(&index) {
        return;
    }
    if let Ok(mut handle) = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&marker)
    {
        let _ = write!(handle, "{boot} {}", identity(&metadata));
    }
}

fn unlink_matching(path: &Path, expected: &str) -> bool {
    path.parent().is_some_and(direct_dir)
        && single_file(path).is_some_and(|m| identity(&m) == expected)
        && fs::remove_file(path).is_ok()
}

fn reap_released(cache: &Path, boot: i32, now: SystemTime) {
    if boot < 0 {
        return;
    }
    let root = cache.join("shared_exports");
    let index = cache.join(RELEASED);
    if !direct_dir(&index) || !direct_dir(&root) {
        return;
    }
    let Ok(entries) = fs::read_dir(&index) else {
        return;
    };
    let mut eligible = Vec::new();
    let mut total = 0u64;
    for entry in entries.flatten() {
        let marker = entry.path();
        let Some(name) = marker
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|n| generated_export(n))
        else {
            continue;
        };
        let Some(meta) = single_file(&marker).filter(|m| m.len() <= 192) else {
            continue;
        };
        let Ok(mut file) = fs::File::open(&marker) else {
            continue;
        };
        let mut record = String::new();
        if (&mut file).take(193).read_to_string(&mut record).is_err() {
            continue;
        }
        let Some((epoch, stamp)) = record.split_once(' ') else {
            continue;
        };
        let Ok(epoch) = epoch.parse::<u32>() else {
            continue;
        };
        let payload = root.join(name);
        let Some(current) = single_file(&payload) else {
            if matches!(fs::symlink_metadata(&payload), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
            {
                unlink_matching(&marker, &identity(&meta));
            }
            continue;
        };
        if identity(&current) != stamp {
            continue;
        }
        let bytes = current.len();
        total = total.saturating_add(bytes);
        if epoch >= boot as u32 {
            continue;
        }
        let Ok(modified) = meta.modified() else {
            continue;
        };
        let Ok(age) = now.duration_since(modified) else {
            continue;
        };
        eligible.push((
            age,
            bytes,
            payload,
            stamp.to_owned(),
            marker,
            identity(&meta),
        ));
    }
    eligible.sort_unstable_by_key(|row| std::cmp::Reverse(row.0));
    for (age, bytes, path, stamp, marker, marker_id) in eligible {
        if age < GRACE && total <= SOFT_BYTES {
            break;
        }
        if single_file(&marker).is_some_and(|m| identity(&m) == marker_id)
            && unlink_matching(&path, &stamp)
        {
            total = total.saturating_sub(bytes);
            unlink_matching(&marker, &marker_id);
        }
    }
}

// Only names minted for an *unpublished* diagnostic data ZIP or its temporary
// frozen SQLite copy. The final export, real databases and SAF files never
// receive this prefix. A later boot establishes that no writer can remain.
fn abandoned_data_stage(name: &str, current_boot: i32) -> bool {
    if current_boot <= 0 {
        return false;
    }
    let (name, nested) = if let Some(rest) = name.strip_prefix("..tenfold_dstage1_") {
        (rest, true)
    } else if let Some(rest) = name.strip_prefix(".tenfold_dstage1_") {
        (rest, false)
    } else {
        return false;
    };
    let Some((epoch, rest)) = name.split_once('_') else {
        return false;
    };
    if !numeric(epoch, 10)
        || !epoch
            .parse::<i32>()
            .is_ok_and(|e| e >= 0 && e < current_boot)
    {
        return false;
    }
    let Some((id, tail)) = rest.split_once('_') else {
        return false;
    };
    if id.len() != 36
        || !id.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            14 => b == b'4',
            19 => matches!(b, b'8' | b'9' | b'a' | b'b'),
            _ => b.is_ascii_digit() || (b'a'..=b'f').contains(&b),
        })
    {
        return false;
    }
    let core = ["-journal", "-wal", "-shm"]
        .iter()
        .find_map(|suffix| tail.strip_suffix(suffix))
        .unwrap_or(tail);
    if !nested && core == "db" {
        return true;
    }
    let temp = if nested {
        core.strip_prefix("db.")
    } else if core == tail {
        core.strip_prefix("z.")
    } else {
        None
    };
    temp.and_then(|n| n.strip_suffix(".tmp"))
        .is_some_and(|n| numeric(n, 20))
}

fn reap_abandoned_data_stages(cache: &Path, boot: i32) {
    let root = cache.join("shared_exports");
    if !direct_dir(&root) {
        return;
    }
    let Ok(entries) = fs::read_dir(&root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !entry
            .file_name()
            .to_str()
            .is_some_and(|name| abandoned_data_stage(name, boot))
        {
            continue;
        }
        if let Some(meta) = single_file(&path) {
            unlink_matching(&path, &identity(&meta));
        }
    }
}

// The generated decoder waits for this process-wide barrier before opening
// any PCM. Only stale, private scratch left by a dead process is considered.
fn reap_stale_pcm(cache: &Path, now: SystemTime) {
    let root = cache.join("note_transcription");
    if !direct_dir(&root) {
        return;
    }
    let Ok(entries) = fs::read_dir(&root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_prefix("note_media_"))
            .and_then(|s| s.strip_suffix(".pcm"))
            .is_some_and(|id| numeric(id, 20))
        {
            continue;
        }
        let Some(m) = single_file(&path) else {
            continue;
        };
        if m.modified()
            .ok()
            .and_then(|t| now.duration_since(t).ok())
            .is_some_and(|age| age >= GRACE)
        {
            unlink_matching(&path, &identity(&m));
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeMaintainExportCache(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    cache: jni::objects::JString,
    released: jni::objects::JString,
    boot: jni::sys::jint,
    possible_grant: jni::sys::jboolean,
) {
    let Ok(cache) = env.get_string(&cache).map(String::from) else {
        return;
    };
    let Ok(released) = env.get_string(&released).map(String::from) else {
        return;
    };
    maintain(Path::new(&cache), &released, boot, possible_grant != 0);
}

fn maintain(cache: &Path, released: &str, boot: i32, possible_grant: bool) {
    if cache.file_name().is_none_or(|s| s != "cache") || !direct_dir(cache) {
        return;
    }
    let Ok(_guard) = LOCK.lock() else { return };
    if boot >= 0 {
        BEFORE_FIRST_VALID_BOOT.call_once(|| reap_abandoned_data_stages(cache, boot));
    }
    BEFORE_FIRST_DECODER.call_once(|| reap_stale_pcm(cache, SystemTime::now()));
    if !released.is_empty() {
        retire(cache, Path::new(released), boot, possible_grant);
    } else {
        reap_released(cache, boot, SystemTime::now());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Sandbox(PathBuf);
    impl Sandbox {
        fn new() -> Self {
            static SERIAL: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "tenfold-scratch-{}-{}",
                std::process::id(),
                SERIAL.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            let dir = path.join("cache");
            fs::create_dir_all(dir.join("shared_exports")).unwrap();
            fs::create_dir(dir.join("note_transcription")).unwrap();
            Sandbox(dir)
        }
        fn export(&self, kind: &str, n: usize, ext: &str) -> PathBuf {
            let name = format!("{kind}_20261216_120000_00000000-0000-4000-a000-{n:012x}.{ext}");
            let path = self.0.join("shared_exports").join(name);
            fs::write(&path, format!("snapshot {n}")).unwrap();
            path
        }
    }
    impl Drop for Sandbox {
        fn drop(&mut self) {
            // Only the unique synthetic directory created above.
            let _ = fs::remove_dir_all(self.0.parent().unwrap());
        }
    }

    #[test]
    fn only_prior_boot_working_files_are_reclaimed() {
        let dir = Sandbox::new();
        let owned = dir.0.join("shared_exports");
        let id = "b5555555-2222-4777-a555-111111111111";
        let tag = format!(".tenfold_dstage1_4_{id}_");
        let mut stale = vec![];
        for s in [
            format!("{tag}z.733.tmp"),
            format!("{tag}db"),
            format!("{tag}db-wal"),
            format!(".{tag}db.333.tmp"),
            format!(".{tag}db.333.tmp-journal"),
        ] {
            let path = owned.join(s);
            fs::write(&path, b"old scratch").unwrap();
            stale.push(path);
        }
        // Sparse logical size is not physical disk use or device evidence.
        fs::OpenOptions::new()
            .write(true)
            .open(&stale[0])
            .unwrap()
            .set_len(2u64 << 30)
            .unwrap();
        let mut physical = fs::OpenOptions::new().write(true).open(&stale[1]).unwrap();
        let chunk = [0x5bu8; 64 * 1024];
        for _ in 0..256 {
            physical.write_all(&chunk).unwrap();
        }
        physical.sync_all().unwrap();
        let bytes = physical.metadata().unwrap().blocks() * 512;
        drop(physical);
        assert_eq!(fs::metadata(&stale[1]).unwrap().len(), 16 * 1024 * 1024);
        eprintln!(
            "synthetic SQLite-workfile: length=16777216 allocated_before={} after=absent (fixture)",
            bytes
        );
        let mut keep = vec![];
        for name in [
            format!(".tenfold_dstage1_5_{id}_db"),
            format!(".tenfold_dstage1_6_{id}_db"),
            format!("{tag}db.notes"),
            format!("{tag}z.12.tmp-shm"),
            format!("{tag}z.tmp"),
            format!("{tag}db.1.tmp"),
            format!(".{tag}db.8.tmp.bak"),
            format!("{tag}db-journalx"),
            format!(".tenfold_dstage1_4_unknown_db"),
            format!("tenfold_data_20261216_120000_{id}.zip"),
            format!(".tenfold_data_20261216_120000_{id}.zip.app_state.db"),
            "app_state.db".into(),
            "app_state.db-wal".into(),
            "notes.png".into(),
        ] {
            let p = owned.join(name);
            fs::write(&p, b"keep me").unwrap();
            keep.push(p);
        }
        let alias = owned.join(format!("{tag}z.21.tmp"));
        fs::hard_link(&keep[0], &alias).unwrap();
        let sym = owned.join(format!("{tag}z.22.tmp"));
        std::os::unix::fs::symlink(&keep[0], &sym).unwrap();
        let sub = owned.join(format!("{tag}z.23.tmp"));
        fs::create_dir(&sub).unwrap();
        fs::write(sub.join("inner"), b"leave intact").unwrap();
        reap_abandoned_data_stages(&dir.0, -1);
        reap_abandoned_data_stages(&dir.0, 4);
        assert!(stale.iter().all(|p| p.exists()));
        reap_abandoned_data_stages(&dir.0, 5);
        reap_abandoned_data_stages(&dir.0, 5);
        assert!(stale.iter().all(|p| !p.exists()));
        for p in keep {
            assert_eq!(fs::read(p).unwrap(), b"keep me");
        }
        assert_eq!(fs::read(&alias).unwrap(), b"keep me");
        assert!(fs::symlink_metadata(sym).unwrap().is_symlink());
        assert_eq!(fs::read(sub.join("inner")).unwrap(), b"leave intact");
    }

    #[test]
    fn thirty_two_attempts_preserve_all_twenty_one_possible_grants() {
        let dir = Sandbox::new();
        let mut kept = vec![];
        for i in 0..32 {
            let path = dir.export("finance_backup_v3.0.3.108", i, "json");
            let opened = i % 3 != 1;
            maintain(&dir.0, path.to_str().unwrap(), 41, opened);
            assert_eq!(opened, path.exists());
            if opened {
                kept.push((i, path));
            }
        }
        assert_eq!(kept.len(), 21);
        let future = SystemTime::now() + GRACE;
        for boot in [-1, 40, 41] {
            reap_released(&dir.0, boot, future);
            for (i, p) in &kept {
                assert_eq!(fs::read_to_string(p).unwrap(), format!("snapshot {i}"));
            }
        }
        reap_released(&dir.0, 42, SystemTime::now());
        assert!(kept.iter().all(|(_, p)| p.exists()));
        reap_released(&dir.0, 42, future);
        assert!(kept.iter().all(|(_, p)| !p.exists()));
    }

    #[test]
    fn no_sweep_of_unregistered_retry_picker_backup_or_restored_files() {
        let dir = Sandbox::new();
        let live = dir.export("tenfold_data", 3, "zip");
        let picker = dir.export("tenfold_data_missing_42", 4, "zip");
        let retry = dir.export("tenfold_log", 5, "txt");
        let old = dir.export("tenfold_log", 6, "txt");
        let preview = dir.export("tenfold_data_missing_2", 7, "zip");
        let external = dir.0.parent().unwrap().join(live.file_name().unwrap());
        fs::write(&external, "external").unwrap();
        let pre_restore = dir.0.join("shared_exports/finance_pre_restore_123.json");
        fs::write(&pre_restore, "pre restore").unwrap();
        for p in [&old, &preview, &external, &pre_restore] {
            retire(&dir.0, p, 1, false);
        }
        reap_released(&dir.0, 23, SystemTime::now() + GRACE);
        assert!(!old.exists() && !preview.exists());
        for p in [&live, &picker, &retry, &pre_restore, &external] {
            assert!(p.is_file());
        }
    }

    #[test]
    fn byte_budget_only_applies_after_verified_boot_change() {
        let dir = Sandbox::new();
        let expired = dir.export("tenfold_data", 42, "zip");
        let fresh = dir.export("tenfold_data", 43, "zip");
        for (p, boot) in [(&expired, 1), (&fresh, 2)] {
            fs::OpenOptions::new()
                .write(true)
                .open(p)
                .unwrap()
                .set_len(SOFT_BYTES + 1)
                .unwrap();
            retire(&dir.0, p, boot, true);
        }
        reap_released(&dir.0, 1, SystemTime::now());
        assert!(expired.exists() && fresh.exists());
        reap_released(&dir.0, 2, SystemTime::now());
        assert!(!expired.exists() && fresh.exists());
        retire(&dir.0, &fresh, 2, false);
        assert!(fresh.exists());
    }

    #[test]
    fn changed_inode_unavailable_boot_and_bad_marker_fail_closed() {
        let dir = Sandbox::new();
        let replaced = dir.export("tenfold_log", 3, "txt");
        let unknown = dir.export("tenfold_log", 4, "txt");
        let damaged = dir.export("tenfold_log", 5, "txt");
        retire(&dir.0, &replaced, 2, true);
        retire(&dir.0, &unknown, -1, true);
        retire(&dir.0, &damaged, 2, true);
        let new_payload = dir.export("tenfold_data", 9, "zip");
        fs::rename(&new_payload, &replaced).unwrap();
        fs::write(
            dir.0.join(RELEASED).join(damaged.file_name().unwrap()),
            "2 garbage",
        )
        .unwrap();
        reap_released(&dir.0, 33, SystemTime::now() + GRACE);
        assert!(unknown.exists() && damaged.exists());
        assert_eq!(fs::read_to_string(&replaced).unwrap(), "snapshot 9");
    }

    #[test]
    fn reject_symbolic_and_hard_links_and_linked_directories() {
        let dir = Sandbox::new();
        let target = dir.export("tenfold_data", 0, "zip");
        let symlink = dir.0.join(
            "shared_exports/tenfold_log_20261216_000000_00000000-0000-4000-8000-000000000000.txt",
        );
        std::os::unix::fs::symlink(&target, &symlink).unwrap();
        let hard = dir.0.join(
            "shared_exports/tenfold_log_20261216_000000_00000000-0000-4000-8000-000000000001.txt",
        );
        fs::hard_link(&target, &hard).unwrap();
        for p in [&symlink, &target, &hard] {
            retire(&dir.0, p, 4, false);
            assert!(p.exists());
        }
        let sibling = dir.0.join("pretend");
        let other = dir.export("tenfold_data", 1, "zip");
        let root = dir.0.join("shared_exports");
        fs::rename(&root, &sibling).unwrap();
        std::os::unix::fs::symlink(&sibling, &root).unwrap();
        retire(&dir.0, &other, 4, false);
        assert!(other.exists());
    }

    #[test]
    fn stale_pcm_only_not_recordings_recent_or_malformed() {
        let dir = Sandbox::new();
        let pcm = dir.0.join("note_transcription");
        let stale = pcm.join("note_media_11234567890123456789.pcm");
        let keep = [
            "note_media_29.pcm",
            "note_media_42.wav",
            "session.pcm",
            "note_media_other.pcm",
        ];
        let now = SystemTime::now();
        fs::File::create(&stale)
            .unwrap()
            .set_len(230_400_000)
            .unwrap();
        for name in keep {
            fs::write(pcm.join(name), "keep").unwrap();
        }
        for name in [
            &stale,
            &pcm.join(keep[1]),
            &pcm.join(keep[2]),
            &pcm.join(keep[3]),
        ] {
            fs::File::open(name)
                .unwrap()
                .set_modified(now - GRACE)
                .unwrap();
        }
        reap_stale_pcm(&dir.0, now);
        assert!(!stale.exists());
        for name in keep {
            assert!(pcm.join(name).exists());
        }
    }
}

#[path = "android_note_share_cache.rs"]
mod note_share_cache;

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeReserveNoteShare(
    mut env: jni::JNIEnv, _class: jni::objects::JClass, cache: jni::objects::JString,
    boot: jni::sys::jint, nonce: jni::objects::JString, extension: jni::objects::JString,
) -> jni::sys::jstring {
    let result = (|| {
        let cache = String::from(env.get_string(&cache).ok()?);
        let nonce = String::from(env.get_string(&nonce).ok()?);
        let ext = String::from(env.get_string(&extension).ok()?);
        let path = note_share_cache::reserve(Path::new(&cache), boot, &nonce, &ext)?;
        Some(env.new_string(path.to_str()?).ok()?.into_raw())
    })();
    result.unwrap_or(std::ptr::null_mut())
}
