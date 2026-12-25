//! Reconnect only for this exact read-only query used by both PNG evidence paths.
use std::{thread::sleep, time::Duration};

const ROOT: &str = "/data/user/0/com.ofairyo.gridtimer/cache/note_shares";
// Enumerate only the two direct, known cache roots. -d refuses to list the
// contents of a directory that happens to match the PNG glob. Do not follow
// a redirected namespace or a symlink that happens to have an export name.
const QUERY: &str = r#"root=/data/user/0/com.ofairyo.gridtimer/cache/note_shares; if [ -d "$root" ] && [ ! -L "$root" ]; then set -- "$root"/note_share_*.png; ns="$root/issued_note_shares_v1"; if [ -d "$ns" ] && [ ! -L "$ns" ]; then set -- "$@" "$ns"/note_share_*.png; fi; ls -1td -- "$@" 2>/dev/null | while IFS= read -r p; do if [ -f "$p" ] && [ ! -L "$p" ]; then printf '%s\n' "$p"; fi; done; fi"#;

fn valid_share_path(path: &str) -> bool {
    let Some(child) = path.strip_prefix(ROOT).and_then(|s| s.strip_prefix('/')) else {
        return false;
    };
    if let Some(name) = child.strip_prefix("issued_note_shares_v1/") {
        let Some((generation, id)) = name
            .strip_prefix("note_share_")
            .and_then(|s| s.strip_suffix(".png"))
            .and_then(|s| s.split_once('_'))
        else {
            return false;
        };
        let known_generation = generation == "unknown"
            || (generation.len() <= 10
                && (generation == "0" || !generation.starts_with('0'))
                && generation.bytes().all(|b| b.is_ascii_digit())
                && generation.parse::<i32>().is_ok_and(|v| v >= 0));
        return known_generation
            && id.len() == 36
            && id.bytes().enumerate().all(|(i, b)| match i {
                8 | 13 | 18 | 23 => b == b'-',
                14 => b == b'4',
                19 => matches!(b, b'8' | b'9' | b'a' | b'b'),
                _ => b.is_ascii_digit() || (b'a'..=b'f').contains(&b),
            });
    }
    // Original millis-based PNG names and native-unavailable createTempFile
    // fallback use a decimal component. No shell metacharacters or descendants.
    child
        .strip_prefix("note_share_")
        .and_then(|s| s.strip_suffix(".png"))
        .is_some_and(|s| {
            !s.is_empty()
                && s.len() <= 40
                && s.strip_prefix('-')
                    .unwrap_or(s)
                    .bytes()
                    .all(|b| b.is_ascii_digit())
                && s != "-"
        })
}

pub fn images(run: impl FnMut(&[&str]) -> Result<String, String>) -> Result<String, String> {
    read(run, |attempt| sleep(Duration::from_millis(350 * attempt)))
}

fn read(
    mut run: impl FnMut(&[&str]) -> Result<String, String>,
    mut wait: impl FnMut(u64),
) -> Result<String, String> {
    for attempt in 1..=3 {
        match run(&["shell", QUERY]) {
            Ok(output) => {
                return Ok(output
                    .lines()
                    .filter(|path| valid_share_path(path))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            Err(error) if attempt < 3 => {
                eprintln!("Android share-cache read failed: {error}");
                wait(attempt);
            }
            Err(error) => return Err(error),
        }
    }
    unreachable!("three bounded attempts")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_share_namespaces_keep_only_exact_generated_png_paths_in_evidence_order() {
        let id = "12345678-0000-4000-a000-000000000001";
        let new = format!("{ROOT}/issued_note_shares_v1/note_share_17_{id}.png");
        let old = format!("{ROOT}/note_share_176555555555511222333444.png");
        let unknown = format!("{ROOT}/issued_note_shares_v1/note_share_unknown_{id}.png");
        let paths = [
            new.clone(),
            format!("{ROOT}/issued_note_shares_v1/note_share_017_{id}.png"),
            format!("{ROOT}/issued_note_shares_v1/note_share_2147483648_{id}.png"),
            format!("{ROOT}/issued_note_shares_v1/note_share_17_1234.png"),
            format!("{ROOT}/issued_note_shares_v1/note_share_17_{id}.html"),
            old.clone(),
            format!("{ROOT}/unrelated/note_share_123.png"),
            format!("{ROOT}other/note_share_123.png"),
            format!("{ROOT}/note_share_1;cat.png"),
            unknown.clone(),
            format!("{ROOT}/note_share_-.png"),
        ];
        let evidence = read(
            |args| {
                assert_eq!(args, ["shell", QUERY]);
                Ok(paths.join("\n"))
            },
            |_| unreachable!(),
        )
        .unwrap();
        assert_eq!(evidence, [new, old, unknown].join("\n"));
    }

    #[test]
    fn temporary_lost_transport_retries_only_the_same_read_and_propagates_final_failure() {
        let mut replies = [
            Err("device 'emulator-5554' not found".to_string()),
            Ok(format!("{ROOT}/note_share_12.png")),
        ]
        .into_iter();
        let evidence = read(
            |args| {
                assert_eq!(args, ["shell", QUERY]);
                replies.next().unwrap()
            },
            |_| {},
        )
        .unwrap();
        assert_eq!(evidence, format!("{ROOT}/note_share_12.png"));
        let mut attempts = 0;
        assert!(read(
            |args| {
                assert_eq!(args, ["shell", QUERY]);
                attempts += 1;
                Err("offline".into())
            },
            |_| {}
        )
        .is_err());
        assert_eq!(attempts, 3);
    }
}
