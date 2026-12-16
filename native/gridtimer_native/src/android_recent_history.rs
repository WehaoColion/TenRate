//! A bounded *placement* hint for frequently recurring small snapshots. It never
//! supplies payload bytes or verification results. The v1 reader and backup
//! format are unchanged and each manifest stands alone, without a delta chain.
use super::{sha256, ChunkId, MAX_CHUNK, MIN_CHUNK};
use std::{collections::VecDeque, sync::Mutex};

const MIN_BYTES: usize = 4096;
const MAX_BYTES: usize = 16 * 1024 - 1;
const MAX_PARTS: usize = 10;
const WINDOW: usize = 8;

#[derive(Default)]
pub(super) struct Recent {
    owner: Option<ChunkId>,
    // Only hashes, no text, keys, workspace names, or sqlite handles.
    signatures: VecDeque<(u64, ChunkId)>,
}

static RECENT: Mutex<Recent> = Mutex::new(Recent {
    owner: None,
    signatures: VecDeque::new(),
});

// A note and its live version repeat the mutation timestamp in a short span.
// Isolate that region; changing a clock must not defeat reuse of the rest.
// This is an optional hint over already-verified bytes. Unknown JSON layouts,
// dispersed timestamps and long IDs simply keep their original packed form.
fn clock_span(raw: &str) -> Option<(usize, usize)> {
    let key = "\"updatedAtEpochMillis\":";
    let mut latest = 0u64;
    let (mut first, mut end) = (0, 0);
    for (index, _) in raw.match_indices(key) {
        let at = index + key.len();
        let suffix = &raw[at..];
        let n = suffix.bytes().take_while(u8::is_ascii_digit).count();
        if !(1..=19).contains(&n) {
            continue;
        }
        let value = suffix[..n].parse::<u64>().ok()?;
        if value > latest {
            first = at;
            latest = value;
        }
        if value == latest {
            end = at + n;
        }
    }
    let begin = first.min(end.checked_sub(MIN_CHUNK)?);
    (latest > 0 && begin >= MIN_CHUNK && end - begin <= 384).then_some((begin, end))
}

impl Recent {
    pub(super) fn plan(&mut self, raw: &[u8], prefix: &str, digest: ChunkId) -> Option<Vec<u8>> {
        if !(MIN_BYTES..=MAX_BYTES).contains(&raw.len()) {
            return None;
        }
        let mut fields = prefix.split('\0');
        let id = fields.nth(2)?.parse::<u64>().ok()?;
        let owner = fields.next()?;
        if id == 0 || owner.is_empty() || owner.len() > 64 {
            return None;
        }
        let owner_hash = sha256(owner.as_bytes());
        if self.owner != Some(owner_hash) {
            self.signatures.clear();
            self.owner = Some(owner_hash);
        }

        let (begin, end) = clock_span(std::str::from_utf8(raw).ok()?)?;
        let mut records = Vec::with_capacity(40 + MAX_PARTS * 34);
        records.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        records.extend_from_slice(&digest);
        records.extend_from_slice(&0u32.to_le_bytes());
        let mut add = |bytes: &[u8]| {
            records.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
            records.extend_from_slice(&sha256(bytes));
        };
        let mut left = &raw[..begin];
        while left.len() > MAX_CHUNK {
            let size = MAX_CHUNK.min(left.len() - MIN_CHUNK);
            add(&left[..size]);
            left = &left[size..];
        }
        add(left);
        add(&raw[begin..end]);
        for part in raw[end..].chunks(MAX_CHUNK) {
            add(part);
        }
        let count = (records.len() - 40) / 34;
        if count > MAX_PARTS {
            return None;
        }
        records[36..40].copy_from_slice(&(count as u32).to_le_bytes());

        // Only admit proven recurrence: except for the volatile span, the
        // entire workspace must already have recurred twice in this window.
        // Distinct row identities prevent a retry from warming itself up.
        let mut stable = ring::digest::Context::new(&ring::digest::SHA256);
        stable.update(&(begin as u32).to_le_bytes());
        stable.update(&raw[..begin]);
        stable.update(&raw[end..]);
        let signature: ChunkId = stable.finish().as_ref().try_into().ok()?;
        self.signatures.retain(|(old_id, _)| *old_id != id);
        let repeated = self
            .signatures
            .iter()
            .filter(|(_, s)| *s == signature)
            .count()
            >= 2;
        if self.signatures.len() == WINDOW {
            self.signatures.pop_front();
        }
        self.signatures.push_back((id, signature));
        repeated.then_some(records)
    }
}

pub(super) fn recent_plan(
    raw: &[u8],
    prefix: &str,
    expected: &str,
    envelope: &str,
    supported: i32,
) -> Option<Vec<u8>> {
    if envelope.len() != 64
        || crate::android_snapshot_verifier::snapshot_table(prefix, supported)
            != Some("snapshot_history")
    {
        return None;
    }
    let (raw, digest) = crate::android_snapshot_verifier::check_snapshot(
        raw, prefix, expected, envelope, supported,
    )?
    .into_parts();
    RECENT.try_lock().ok()?.plan(raw, prefix, digest)
}

#[cfg(all(test, not(target_os = "android")))]
#[path = "android_recent_history_tests.rs"]
mod tests;
