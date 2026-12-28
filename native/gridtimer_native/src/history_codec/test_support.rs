use super::{encode, ChunkError, ChunkId, Manifest};
use std::collections::BTreeMap;

pub(super) fn save(
    raw: &[u8],
    pool: &mut BTreeMap<ChunkId, Vec<u8>>,
) -> Result<Manifest, ChunkError> {
    encode(raw, |id, bytes| {
        if let Some(old) = pool.get(&id) {
            if old != bytes { return Err(ChunkError::Digest); }
        } else {
            pool.insert(id, bytes.to_vec());
        }
        Ok(())
    })
}

pub(super) fn fixture(round: usize, body: &str) -> Vec<u8> {
    // Vary metadata as in a real saved workspace; the large user body
    // stays unchanged except for a final digit. Keep each old revision.
    format!(r#"{{"schemaVersion":15,"revision":{round},"notes":[{{"id":"a","title":"知识","document":{{"blocks":[{{"text":"{body}{}"}}]}},"updatedAt":{round}}}]}}"#, round % 2).into_bytes()
}
