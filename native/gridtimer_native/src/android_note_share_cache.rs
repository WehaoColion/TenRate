//! Only expirable copies of already-exported note PNG/HTML are placed here.
//! The chooser uses a non-persistable READ grant. Process restart, chooser
//! completion, elapsed time, cache pressure or missing boot ID prove nothing.
use std::fs::{self, OpenOptions, ReadDir};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const NAMESPACE: &str = "issued_note_shares_v1";
const BATCH: usize = 16;
static CURSOR: Mutex<Option<(PathBuf, ReadDir)>> = Mutex::new(None);

fn real_dir(path: &Path) -> bool {
    path.is_absolute()
        && fs::symlink_metadata(path).is_ok_and(|m| m.is_dir())
        && fs::canonicalize(path).is_ok_and(|p| p == path)
}

fn uuid_v4(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            14 => b == b'4',
            19 => matches!(b, b'8' | b'9' | b'a' | b'b'),
            _ => b.is_ascii_digit() || (b'a'..=b'f').contains(&b),
        })
}

fn prior_generation(name: &str, boot: i32) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return false;
    };
    let Some((epoch, nonce)) = stem
        .strip_prefix("note_share_")
        .and_then(|s| s.split_once('_'))
    else {
        return false;
    };
    matches!(ext, "html" | "png")
        && uuid_v4(nonce)
        && (epoch.len() == 1 || !epoch.starts_with('0'))
        && epoch.len() <= 10
        && epoch.bytes().all(|b| b.is_ascii_digit())
        && epoch.parse::<i32>().is_ok_and(|e| e >= 0 && e < boot)
}

pub(super) fn reserve(cache: &Path, boot: i32, nonce: &str, extension: &str) -> Option<PathBuf> {
    if cache.file_name()? != "cache"
        || !real_dir(cache)
        || !uuid_v4(nonce)
        || !matches!(extension, "png" | "html")
    {
        return None;
    }
    let share = cache.join("note_shares");
    let root = share.join(NAMESPACE);
    for dir in [&share, &root] {
        match fs::create_dir(dir) {
            Ok(_) => (),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
            Err(_) => return None,
        }
        if !real_dir(dir) {
            return None;
        }
    }
    if boot > 0 {
        if let Ok(mut guard) = CURSOR.try_lock() {
            sweep(&root, boot, &mut guard);
        }
    }
    let generation = if boot < 0 {
        "unknown".to_owned()
    } else {
        boot.to_string()
    };
    let path = root.join(format!("note_share_{generation}_{nonce}.{extension}"));
    // A previous grant must never be quietly overwritten on a name collision.
    OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)
        .ok()?;
    Some(path)
}

// Reuse a directory cursor between exports; no sort, recursive enumeration,
// payload reads, cache index, or O(number of past exports) latency per share.
fn sweep(root: &Path, boot: i32, cursor: &mut Option<(PathBuf, ReadDir)>) -> usize {
    if boot <= 0 || !real_dir(root) {
        return 0;
    }
    if cursor.as_ref().is_none_or(|(old, _)| old != root) {
        *cursor = fs::read_dir(root).ok().map(|dir| (root.to_owned(), dir));
    }
    let Some((_, entries)) = cursor else { return 0 };
    for used in 0..BATCH {
        let Some(entry) = entries.next() else {
            *cursor = None;
            return used;
        };
        let Ok(entry) = entry else { continue };
        if !entry
            .file_name()
            .to_str()
            .is_some_and(|n| prior_generation(n, boot))
        {
            continue;
        }
        let path = entry.path();
        // In this private namespace writers only create exclusive immutable names.
        // Never traverse a child; skip hardlinks, symlinks and unexpected objects.
        if fs::symlink_metadata(&path).is_ok_and(|m| m.is_file() && m.nlink() == 1) {
            let _ = fs::remove_file(path);
        }
    }
    BATCH
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Write, os::unix::fs::symlink};
    fn nonce(i: usize) -> String {
        format!("12345678-0000-4000-a000-{i:012x}")
    }
    struct TestDir(PathBuf);
    impl TestDir {
        fn new(s: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("tenrate-share-v1-{}-{s}", std::process::id()));
            fs::create_dir(&root).unwrap();
            fs::create_dir(root.join("cache")).unwrap();
            Self(root)
        }
        fn cache(&self) -> PathBuf {
            self.0.join("cache")
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn bounded_reboot_reap_preserves_current_grants_and_nonowned_files() {
        let d = TestDir::new("sweep");
        let cache = d.cache();
        let ns = cache.join("note_shares").join(NAMESPACE);
        let mut stale = vec![];
        for i in 0..40 {
            let p = reserve(
                &cache,
                17,
                &nonce(i),
                if i % 2 == 0 { "png" } else { "html" },
            )
            .unwrap();
            let mut f = fs::File::create(&p).unwrap();
            f.write_all(&[0xA5; 64 * 1024]).unwrap();
            f.sync_all().unwrap();
            stale.push(p);
        }
        let expected_bytes = fs::read(&stale[0]).unwrap();
        let logical = stale
            .iter()
            .map(|p| fs::metadata(p).unwrap().len())
            .sum::<u64>();
        let allocated = stale
            .iter()
            .map(|p| fs::metadata(p).unwrap().blocks() * 512)
            .sum::<u64>();
        let current = ns.join(format!("note_share_18_{}.png", nonce(50)));
        let unknown = ns.join(format!("note_share_unknown_{}.html", nonce(55)));
        let next = ns.join(format!("note_share_19_{}.html", nonce(56)));
        let alias = ns.join(format!("note_share_17_{}.png", nonce(57)));
        let hard = ns.join(format!("note_share_17_{}.png", nonce(58)));
        let foreign = ns.join(format!("note_share_17_{}.zip", nonce(66)));
        let legacy = cache.join("note_shares/note_share_1234567890.png");
        let held = d.0.join("historical-attachment");
        for p in [&current, &unknown, &next, &foreign, &held, &legacy] {
            fs::write(p, b"preserve").unwrap();
        }
        symlink(&held, &alias).unwrap();
        fs::hard_link(&held, &hard).unwrap();
        for id in [-1, 0, 17] {
            let mut c = None;
            for _ in 0..9 {
                assert!(sweep(&ns, id, &mut c) <= BATCH);
            }
        }
        for p in &stale {
            assert_eq!(fs::read(p).unwrap(), expected_bytes);
        }
        let mut c = None;
        assert_eq!(sweep(&ns, 18, &mut c), BATCH);
        assert!(stale.iter().filter(|p| !p.exists()).count() <= BATCH);
        drop(c); // OS discarded the cursor on process death; no persistent index to trust.
        let mut restarted = None;
        for _ in 0..16 {
            assert!(sweep(&ns, 18, &mut restarted) <= BATCH);
        }
        assert!(stale.iter().all(|p| !p.exists()));
        for p in [
            &current, &unknown, &next, &foreign, &held, &legacy, &alias, &hard,
        ] {
            assert_eq!(fs::read(p).unwrap(), b"preserve");
        }
        eprintln!("40 interrupted/published share fixtures: logical={} allocated={} remaining_payload=0 bytes",logical,allocated);
    }

    #[test]
    fn no_reuse_or_path_escape_and_unknown_epoch_stays_unclassified() {
        let d = TestDir::new("reserve");
        let cache = d.cache();
        let path = reserve(&cache, 42, &nonce(0), "html").unwrap();
        fs::write(&path, b"first grant").unwrap();
        assert!(reserve(&cache, 42, &nonce(0), "html").is_none());
        assert_eq!(fs::read(&path).unwrap(), b"first grant");
        assert!(reserve(&cache, 42, &nonce(0), "../db").is_none());
        assert!(reserve(&cache, 42, "../trash", "html").is_none());
        let unknown = reserve(&cache, -1, &nonce(1), "png").unwrap();
        assert!(!prior_generation(
            unknown.file_name().unwrap().to_str().unwrap(),
            100
        ));
        let other = TestDir::new("link");
        let target = other.0.join("outside");
        fs::create_dir(&target).unwrap();
        symlink(&target, other.cache().join("note_shares")).unwrap();
        assert!(reserve(&other.cache(), 2, &nonce(1), "png").is_none());
        assert_eq!(fs::read_dir(target).unwrap().count(), 0);
    }
}
