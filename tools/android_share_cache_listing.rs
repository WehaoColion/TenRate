//! Reconnect only for this exact read-only query used by both PNG evidence paths.
use std::{thread::sleep, time::Duration};

const QUERY: &str = "ls -1t /data/user/0/com.ofairyo.gridtimer/cache/note_shares/note_share_*.png 2>/dev/null || true";

pub fn images(run: impl FnMut(&[&str]) -> Result<String, String>) -> Result<String, String> {
    read(run, |attempt| sleep(Duration::from_millis(350 * attempt)))
}

fn read(
    mut run: impl FnMut(&[&str]) -> Result<String, String>,
    mut wait: impl FnMut(u64),
) -> Result<String, String> {
    for attempt in 1..=3 {
        match run(&["shell", QUERY]) {
            Ok(output) => return Ok(output),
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
    fn temporary_lost_transport_retries_only_the_same_read_and_propagates_final_failure() {
        let mut replies = [Err("device 'emulator-5554' not found".to_string()), Ok("note_share_12.png".to_string())].into_iter();
        let evidence = read(|args| {
            assert_eq!(args, ["shell", QUERY]);
            replies.next().unwrap()
        }, |_| {}).unwrap();
        assert_eq!(evidence, "note_share_12.png");
        let mut attempts = 0;
        assert!(read(|args| { assert_eq!(args, ["shell", QUERY]); attempts += 1; Err("offline".into()) }, |_| {}).is_err());
        assert_eq!(attempts, 3);
    }
}
