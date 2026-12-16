//! A bounded *placement* hint for frequently recurring small snapshots. It never
//! supplies payload bytes or verification results. The v1 reader and backup
//! format are unchanged and each manifest stands alone, without a delta chain.
use super::{sha256, ChunkId, MAX_CHUNK, MIN_CHUNK};
use std::{collections::VecDeque, ops::Range, sync::Mutex};

const MIN_BYTES: usize = 4096;
const MAX_BYTES: usize = 16 * 1024 - 1;
const MAX_PARTS: usize = 10;
const WINDOW: usize = 8;

struct Observation {
    id: u64,
    stable: ChunkId,
    revision: Option<ChunkId>,
}

#[derive(Default)]
pub(super) struct Recent {
    owner: Option<ChunkId>,
    // Only hashes, no text, keys, workspace names, or sqlite handles.
    signatures: VecDeque<Observation>,
}

static RECENT: Mutex<Recent> = Mutex::new(Recent {
    owner: None,
    signatures: VecDeque::new(),
});

// A periodic revision can carry the live clock as well. Recognize only
// the bounded revision list immediately preceding the versions field. This
// is a placement hint, never a parser for recovering or changing any bytes.
fn revision_list(raw: &str) -> Option<Range<usize>> {
    let start = raw.find("\"revisions\":[{")?;
    let stop = start + raw[start..].find("],\"versions\":[")?;
    (stop - start <= 2 * MAX_CHUNK && raw[start..stop].contains("\"capturedAtEpochMillis\":"))
        .then_some(start..stop)
}

// A note and its live version repeat the mutation timestamp in a short span.
// Isolate that region; changing a clock must not defeat reuse of the rest.
// This is an optional hint over already-verified bytes. Unknown JSON layouts,
// dispersed timestamps and long IDs simply keep their original packed form.
fn clock_span(raw: &str, revisions: Option<&Range<usize>>) -> Option<(usize, usize)> {
    let key = "\"updatedAtEpochMillis\":";
    let mut latest = 0u64;
    let (mut first, mut end) = (0, 0);
    for (index, _) in raw.match_indices(key) {
        let at = index + key.len();
        if revisions.is_some_and(|range| range.contains(&at)) {
            continue;
        }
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
    // Require two distinct observations of all stable bytes. At a revision
    // rollover the old revision must itself have recurred twice, and be the
    // only alternative to this one. A stream of new revisions falls back to
    // ordinary packing rather than paying for a new overflow page each time.
    fn observe(&mut self, next: Observation) -> bool {
        self.signatures.retain(|old| old.id != next.id);
        let mut hits = 0;
        let mut misses = 0;
        let mut prior = None;
        let mut mixed = false;
        for old in self
            .signatures
            .iter()
            .filter(|old| old.stable == next.stable)
        {
            if old.revision == next.revision {
                hits += 1;
            } else {
                mixed |= misses > 0 && prior != old.revision;
                prior = old.revision;
                misses += 1;
            }
        }
        if self.signatures.len() == WINDOW {
            self.signatures.pop_front();
        }
        self.signatures.push_back(next);
        hits >= 2 || (!mixed && misses >= 2)
    }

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

        let text = std::str::from_utf8(raw).ok()?;
        let revisions = revision_list(text);
        let (begin, end) = clock_span(text, revisions.as_ref())?;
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

        // At most one existing pre-clock chunk can vary in addition to
        // the clock. Match everything else byte-for-byte by digest, including
        // both region offsets. The planner's original v1 boundaries and
        // complete authenticated payload are unchanged.
        let mut stable = ring::digest::Context::new(&ring::digest::SHA256);
        stable.update(&(begin as u32).to_le_bytes());
        let revision = revisions.and_then(|range| {
            // The last pre-clock block may borrow from the penultimate
            // block so that all nonterminal chunks are at least MIN_CHUNK.
            let boundary = (range.start / MAX_CHUNK + 1) * MAX_CHUNK;
            let stop = range.end.min(boundary).min(begin - MIN_CHUNK);
            if range.end > begin || stop <= range.start {
                return None;
            }
            stable.update(&(range.start as u32).to_le_bytes());
            stable.update(&(stop as u32).to_le_bytes());
            stable.update(&raw[..range.start]);
            stable.update(&raw[stop..begin]);
            Some(sha256(&raw[range.start..stop]))
        });
        if revision.is_none() {
            stable.update(&raw[..begin]);
        }
        stable.update(&raw[end..]);
        let stable = stable.finish().as_ref().try_into().ok()?;
        self.observe(Observation {
            id,
            stable,
            revision,
        })
        .then_some(records)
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
