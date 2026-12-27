// 3.0.3.147 - 大快照使用内容边界分块，保持小快照格式
// v3.0.2.86 - Bound recovery allocation by verified chunks and reject impossible suffixes early.
// v3.0.2.84 - Use stable Rust const integer widening for the gear table.
// v3.0.2.83 - Precompute chunk gear values and build the native plan in one buffer.
// v3.0.2.80 - Reject impossible chunk counts before allocations and database lookups.
// v3.0.2.66 - Share bounded, workspace-scoped authenticated chunk recovery between Android JNI and SQLite tests.
// v3.0.2.64 - Bound and authenticate the Android native history chunk write plan.
//! Lossless, bounded content-addressed building blocks for Android recovery history.
//!
//! This is a codec, not a database migration. Its caller must first verify the
//! existing row envelope, scope every chunk key to the workspace, and publish
//! the manifest and referenced chunks in the same transaction. A stored row's
//! independently authenticated digest remains authoritative. Never remove a
//! legacy payload until the new representation has been read back and verified.
use ring::digest::{digest, SHA256};

#[path = "android_recent_history.rs"]
mod recent;

pub const MAX_RAW_BYTES: usize = 128 * 1024 * 1024;
const MIN_CHUNK: usize = 256;
const MAX_CHUNK: usize = 2048;
const BOUNDARY_MASK: u64 = 511;
const SMALL_LIMIT: usize = 2 * 1024 * 1024;
// Existing Android manifests are limited to SMALL_LIMIT. Larger snapshots
// use fewer SQLite lookups. The plan length field is an unsigned u16.
fn geometry(bytes: usize) -> (usize, usize, u64) {
    if bytes > SMALL_LIMIT { (8192, 61440, 16383) }
    else { (MIN_CHUNK, MAX_CHUNK, BOUNDARY_MASK) }
}
const MAX_CHUNKS: usize = MAX_RAW_BYTES.div_ceil(MIN_CHUNK);

pub type ChunkId = [u8; 32];

// Every chunk is at most MAX_CHUNK bytes; all except the last have
// at least MIN_CHUNK bytes. Reject impossible manifests before reserving
// their declared output or crossing the JNI/SQLite boundary.
fn valid_chunk_count(raw_bytes: usize, count: usize) -> bool {
    let (min, max, _) = geometry(raw_bytes);
    (1..=MAX_RAW_BYTES).contains(&raw_bytes)
        && count >= raw_bytes.div_ceil(max)
        && count <= raw_bytes.div_ceil(min)
        && count <= MAX_CHUNKS
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub raw_bytes: usize,
    pub raw_digest: ChunkId,
    pub chunks: Vec<ChunkId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChunkError {
    Length,
    Missing,
    Digest,
    Storage,
}

pub fn sha256(bytes: &[u8]) -> ChunkId {
    let mut out = [0; 32];
    out.copy_from_slice(digest(&SHA256, bytes).as_ref());
    out
}

// A deterministic gear value, independent of process, platform and Rust's
// randomized hash maps. Hash boundaries, not fixed offsets, allow a small
// insertion to resynchronize with an unchanged following region.
const fn gear(byte: u8) -> u64 {
    let mut x = (byte as u64).wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

// Compile the deterministic gear table once. The on-disk chunk boundaries
// stay identical; the hot byte loop does not repeat the mixing multiplications.
const GEAR_TABLE: [u64; 256] = {
    let mut table = [0; 256];
    let mut i = 0;
    while i < table.len() {
        table[i] = gear(i as u8);
        i += 1;
    }
    table
};

/// The sink must compare an already-present chunk byte-for-byte before
/// accepting it, and must not publish partial manifests on failure.
pub fn encode(
    raw: &[u8],
    mut put: impl FnMut(ChunkId, &[u8]) -> Result<(), ChunkError>,
) -> Result<Manifest, ChunkError> {
    let mut chunks = Vec::new();
    visit_chunks(raw, |id, part| {
        chunks.try_reserve(1).map_err(|_| ChunkError::Storage)?;
        put(id, part)?;
        chunks.push(id);
        Ok(())
    })?;
    Ok(Manifest {
        raw_bytes: raw.len(),
        raw_digest: sha256(raw),
        chunks,
    })
}

fn visit_chunks(
    raw: &[u8],
    mut put: impl FnMut(ChunkId, &[u8]) -> Result<(), ChunkError>,
) -> Result<(), ChunkError> {
    if raw.is_empty() || raw.len() > MAX_RAW_BYTES {
        return Err(ChunkError::Length);
    }
    // Each shift removes one bit of influence. By the first permitted
    // boundary only the low mask bits can affect the decision.
    // SHA-256 covers the skipped prefix too.
    let (min, max, mask) = geometry(raw.len());
    let window = mask.ilog2() as usize + 1;
    let mut remaining = raw;
    while !remaining.is_empty() {
        let limit = remaining.len().min(max);
        let mut size = limit;
        if limit > min {
            let mut hash = 0u64;
            for (i, &byte) in remaining[..limit].iter().enumerate().skip(min - window) {
                hash = hash.wrapping_shl(1).wrapping_add(GEAR_TABLE[usize::from(byte)]);
                if i + 1 >= min && hash & mask == 0 {
                    size = i + 1;
                    break;
                }
            }
        }
        let (part, rest) = remaining.split_at(size);
        put(sha256(part), part)?;
        remaining = rest;
    }
    Ok(())
}

/// Verify every fetched chunk and the complete original byte sequence. No
/// prefix is returned on failure. The expected digest comes from the existing
/// authenticated history row, not from the manifest being decoded.
pub fn decode(
    manifest: &Manifest,
    expected: ChunkId,
    get: impl FnMut(&ChunkId) -> Result<Option<Vec<u8>>, ChunkError>,
) -> Result<Vec<u8>, ChunkError> {
    decode_with_row_check(manifest, expected, get, |raw| sha256(raw) == expected)
}

// Both callers authenticate the complete byte sequence against the row's
// independent digest. A sealed row's verifier additionally checks its envelope
// and schema, so it need not hash the payload a second time here.
fn decode_with_row_check(
    manifest: &Manifest,
    expected: ChunkId,
    mut get: impl FnMut(&ChunkId) -> Result<Option<Vec<u8>>, ChunkError>,
    verify_row: impl FnOnce(&[u8]) -> bool,
) -> Result<Vec<u8>, ChunkError> {
    if !valid_chunk_count(manifest.raw_bytes, manifest.chunks.len()) {
        return Err(ChunkError::Length);
    }
    if manifest.raw_digest != expected {
        return Err(ChunkError::Digest);
    }
    let mut out = Vec::new();
    // Do not allocate the entire declared row before the first valid chunk.
    let (min, max, _) = geometry(manifest.raw_bytes);
    for (i, id) in manifest.chunks.iter().enumerate() {
        let bytes = get(id)?.ok_or(ChunkError::Missing)?;
        if bytes.is_empty()
            || bytes.len() > max
            || (i + 1 != manifest.chunks.len() && bytes.len() < min)
            || bytes.len() > manifest.raw_bytes - out.len()
        {
            return Err(ChunkError::Length);
        }
        let required = out.len() + bytes.len();
        let remaining = manifest.raw_bytes - required;
        let chunks_left = manifest.chunks.len() - i - 1;
        // Only the last chunk may be shorter than MIN_CHUNK. Reject a
        // manifest whose remaining length can no longer be represented.
        let min_remaining = if chunks_left == 0 { 0 } else { (chunks_left - 1) * min + 1 };
        if remaining < min_remaining || remaining > chunks_left * max {
            return Err(ChunkError::Length);
        }
        if sha256(&bytes) != *id {
            return Err(ChunkError::Digest);
        }
        // Small ordinary snapshots retain one allocation. For a large
        // untrusted manifest, grow only as authenticated chunks arrive,
        // with a geometric target capped at the declared row size.
        if required > out.capacity() {
            let target = manifest.raw_bytes.min(required.max(out.capacity().saturating_mul(2)).max(64 * 1024));
            out.try_reserve_exact(target - out.len()).map_err(|_| ChunkError::Storage)?;
        }
        out.extend_from_slice(&bytes);
    }
    if out.len() != manifest.raw_bytes {
        return Err(ChunkError::Length);
    }
    if !verify_row(&out) {
        return Err(ChunkError::Digest);
    }
    Ok(out)
}

/// Parse a database manifest without trusting its stored lengths or digest.
/// The caller must supply an independently read history-row envelope.
pub fn manifest_from_storage(raw_bytes: usize, raw_digest: &[u8], ordered_ids: &[u8]) -> Result<Manifest, ChunkError> {
    if ordered_ids.len() % 32 != 0 || !valid_chunk_count(raw_bytes, ordered_ids.len() / 32) {
        return Err(ChunkError::Length);
    }
    let raw_digest = raw_digest.try_into().map_err(|_| ChunkError::Digest)?;
    let mut chunks = Vec::new();
    chunks.try_reserve_exact(ordered_ids.len() / 32).map_err(|_| ChunkError::Storage)?;
    for id in ordered_ids.chunks_exact(32) {
        chunks.push(id.try_into().map_err(|_| ChunkError::Digest)?);
    }
    Ok(Manifest { raw_bytes, raw_digest, chunks })
}

/// Common recovery gate for Android and the host SQLite contract. The lookup
/// receives the authenticated row's workspace, never an owner from a manifest.
/// No partial result can escape on a missing, corrupt, or reordered chunk.
pub fn restore_authenticated_history(
    manifest: &Manifest,
    prefix: &str,
    expected: &str,
    envelope: &str,
    supported: i32,
    mut get: impl FnMut(&str, &ChunkId) -> Result<Option<Vec<u8>>, ChunkError>,
) -> Result<Vec<u8>, ChunkError> {
    if crate::android_snapshot_verifier::snapshot_table(prefix, supported) != Some("snapshot_history")
        || envelope.len() != 64 || !envelope.bytes().all(|b| b.is_ascii_hexdigit())
        || expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(ChunkError::Digest);
    }
    let owner = prefix.split('\0').nth(3).filter(|owner| !owner.is_empty()).ok_or(ChunkError::Digest)?;
    let mut digest = [0u8; 32];
    for (i, pair) in expected.as_bytes().chunks_exact(2).enumerate() {
        let pair = std::str::from_utf8(pair).map_err(|_| ChunkError::Digest)?;
        digest[i] = u8::from_str_radix(pair, 16).map_err(|_| ChunkError::Digest)?;
    }
    decode_with_row_check(
        manifest,
        digest,
        |id| get(owner, id),
        |raw| crate::android_snapshot_verifier::verify_snapshot(raw, prefix, expected, envelope, supported),
    )
}

/// The production adapter must provide a readChunk(String, byte[]) callback
/// on its pinned SQLite transaction, scoped by workspace and SHA-256. This
/// native endpoint is not itself a schema migration or a publication receipt.
#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativeRestoreHistoryChunks(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    reader: jni::objects::JObject,
    raw_bytes: i32,
    manifest_digest: jni::objects::JByteArray,
    ordered_ids: jni::objects::JByteArray,
    prefix: jni::objects::JString,
    expected: jni::objects::JString,
    envelope: jni::objects::JString,
    supported: i32,
) -> jni::sys::jbyteArray {
    use jni::objects::{JByteArray, JValue};
    use jni::signature::ReturnType;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let raw_bytes = usize::try_from(raw_bytes).ok()?;
        let ids_len = usize::try_from(env.get_array_length(&ordered_ids).ok()?).ok()?;
        if ids_len % 32 != 0 || !valid_chunk_count(raw_bytes, ids_len / 32)
            || env.get_array_length(&manifest_digest).ok()? != 32 || reader.is_null()
        {
            return None;
        }
        let digest = env.convert_byte_array(&manifest_digest).ok()?;
        let ids = env.convert_byte_array(&ordered_ids).ok()?;
        let manifest = manifest_from_storage(raw_bytes, &digest, &ids).ok()?;
        let prefix = env.get_string(&prefix).map(String::from).ok()?;
        let expected = env.get_string(&expected).map(String::from).ok()?;
        let envelope = env.get_string(&envelope).map(String::from).ok()?;
        // One workspace and one receiver class for this restore only. Lazy
        // setup keeps rejected manifests from making any reader lookups.
        let mut callback = None;
        let raw = restore_authenticated_history(&manifest, &prefix, &expected, &envelope, supported, |owner, id| {
            if callback.is_none() {
                let setup = (|| -> jni::errors::Result<_> {
                    let owner = env.auto_local(env.new_string(owner)?);
                    let class = env.get_object_class(&reader)?;
                    let class = env.auto_local(class);
                    let method = env.get_method_id(&class, "readChunk", "(Ljava/lang/String;[B)[B")?;
                    Ok((owner, class, method))
                })().map_err(|_| ChunkError::Storage)?;
                callback = Some(setup);
            }
            let (owner, _class_ref, method) = callback.as_ref().ok_or(ChunkError::Storage)?;
            // Local references are bounded even for a 128 MiB history row.
            env.with_local_frame(8, |env| -> jni::errors::Result<Option<Vec<u8>>> {
                let digest = env.byte_array_from_slice(id)?;
                let args = [JValue::Object(owner.as_ref()).as_jni(), JValue::Object(digest.as_ref()).as_jni()];
                // SAFETY: GetMethodID checked the exact instance descriptor
                // on this receiver's retained class. The immutable String
                // and fresh byte[] are live in the outer/inner JNI frames.
                let object = unsafe {
                    env.call_method_unchecked(&reader, *method, ReturnType::Array, &args)
                }?.l()?;
                if object.is_null() { return Ok(None); }
                let array = JByteArray::from(object);
                let length = env.get_array_length(&array)?;
                if length <= 0 || length as usize > geometry(raw_bytes).1 { return Ok(None); }
                Ok(Some(env.convert_byte_array(&array)?))
            }).map_err(|_| ChunkError::Storage)
        }).ok()?;
        env.byte_array_from_slice(&raw).ok().map(|array| array.into_raw())
    })).ok().flatten().unwrap_or(std::ptr::null_mut());
    if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
    result
}

/// Android's storage adapter receives only a bounded, ordered write plan:
/// little-endian raw length, raw SHA-256, count, then (u16 length, SHA-256)
/// for each chunk. Payload bytes remain in the caller's buffer. No record is
/// authorized to migrate unless its original digest AND envelope verify.
pub fn authenticated_chunk_plan(
    raw: &[u8],
    prefix: &str,
    expected: &str,
    envelope: &str,
    supported: i32,
) -> Option<Vec<u8>> {
    if raw.is_empty() || raw.len() > MAX_RAW_BYTES || envelope.len() != 64
        || crate::android_snapshot_verifier::snapshot_table(prefix, supported) != Some("snapshot_history")
    {
        return None;
    }
    let (raw, digest) = crate::android_snapshot_verifier::check_snapshot(
        raw, prefix, expected, envelope, supported,
    )?.into_parts();
    // Emit the wire records directly. No parallel Vec<ChunkId> or second
    // payload digest is needed while the verified slice is borrowed.
    let mut plan = vec![0u8; 40];
    visit_chunks(raw, |id, part| {
        plan.try_reserve(34).map_err(|_| ChunkError::Storage)?;
        plan.extend_from_slice(&(part.len() as u16).to_le_bytes());
        plan.extend_from_slice(&id);
        Ok(())
    }).ok()?;
    let count = (plan.len() - 40) / 34;
    plan[..4].copy_from_slice(&(raw.len() as u32).to_le_bytes());
    plan[4..36].copy_from_slice(&digest);
    plan[36..40].copy_from_slice(&(count as u32).to_le_bytes());
    Some(plan)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativeHistoryChunkPlan(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    raw: jni::objects::JByteArray,
    prefix: jni::objects::JString,
    expected: jni::objects::JString,
    envelope: jni::objects::JString,
    supported: i32,
) -> jni::sys::jbyteArray {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let length = usize::try_from(env.get_array_length(&raw).ok()?).ok()?;
        if length == 0 || length > MAX_RAW_BYTES { return None; }
        let prefix = env.get_string(&prefix).map(String::from).ok()?;
        let expected = env.get_string(&expected).map(String::from).ok()?;
        let envelope = env.get_string(&envelope).map(String::from).ok()?;
        // Caller owns the immutable input for the duration of the JNI call.
        // Release the VM buffer before allocating the returned plan array.
        let plan = {
            let bytes = unsafe { env.get_array_elements(&raw, jni::objects::ReleaseMode::NoCopyBack) }.ok()?;
            let buffer = unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast(), bytes.len()) };
            if length < 16 * 1024 {
                recent::recent_plan(buffer, &prefix, &expected, &envelope, supported)?
            } else {
                authenticated_chunk_plan(buffer, &prefix, &expected, &envelope, supported)?
            }
        };
        env.byte_array_from_slice(&plan).ok().map(|array| array.into_raw())
    })).ok().flatten().unwrap_or(std::ptr::null_mut());
    if env.exception_check().unwrap_or(false) { let _ = env.exception_clear(); }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::io::Write;
    use flate2::{write::ZlibEncoder, Compression};

    fn save(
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

    fn load(manifest: &Manifest, raw: &[u8], pool: &BTreeMap<ChunkId, Vec<u8>>) -> Result<Vec<u8>, ChunkError> {
        decode(manifest, sha256(raw), |id| Ok(pool.get(id).cloned()))
    }

    fn fixture(round: usize, body: &str) -> Vec<u8> {
        // Vary metadata as in a real saved workspace; the large user body
        // stays unchanged except for a final digit. Keep each old revision.
        format!(r#"{{"schemaVersion":15,"revision":{round},"notes":[{{"id":"a","title":"知识","document":{{"blocks":[{{"text":"{body}{}"}}]}},"updatedAt":{round}}}]}}"#, round % 2).into_bytes()
    }

    #[test]
    fn thousands_of_fixed_length_edits_share_payload_without_losing_any_revision() {
        let mut seed = 7u32;
        let body: String = (0..10_000).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            char::from_u32(0x4e00 + ((seed >> 8) % 2000)).unwrap()
        }).collect();
        let mut pool = BTreeMap::new();
        let mut manifests = Vec::new();
        let mut old_bytes = 0usize;
        for round in 0..2500 {
            let raw = fixture(round, &body);
            let manifest = save(&raw, &mut pool).unwrap();
            let mut old = ZlibEncoder::new(Vec::new(), Compression::fast());
            old.write_all(&raw).unwrap();
            old_bytes += old.finish().unwrap().len();
            manifests.push(manifest);
        }
        // Every row has its own ordered manifest; count its full hash list
        // and length/digest in addition to all unique chunk payloads and keys.
        let unique: usize = pool.values().map(|x| x.len() + 32).sum();
        let references: usize = manifests.iter().map(|m| 40 + m.chunks.len() * 32).sum();
        let new_bytes = unique + references;
        println!("logical_history_bytes_old_zlib={old_bytes} chunk_payload_and_manifest_bytes={new_bytes} unique_chunks={}", pool.len());
        assert!(new_bytes < old_bytes / 2, "no substantial lossless reduction");
        for (round, manifest) in manifests.iter().enumerate() {
            let raw = fixture(round, &body);
            assert_eq!(load(manifest, &raw, &pool).unwrap(), raw);
        }
    }

    #[test]
    fn rejects_missing_corrupt_reordered_and_forged_history() {
        let raw = (0..6000).map(|x| (x % 251) as u8).collect::<Vec<_>>();
        let mut pool = BTreeMap::new();
        let manifest = save(&raw, &mut pool).unwrap();
        assert_eq!(load(&manifest, &raw, &pool).unwrap(), raw);
        let first = manifest.chunks[0];
        let mut wrong = pool.clone();
        wrong.remove(&first);
        assert_eq!(load(&manifest, &raw, &wrong), Err(ChunkError::Missing));
        wrong = pool.clone();
        wrong.get_mut(&first).unwrap()[0] ^= 1;
        assert_eq!(load(&manifest, &raw, &wrong), Err(ChunkError::Digest));
        let mut reordered = manifest.clone();
        let different = reordered.chunks.iter().position(|id| *id != first).unwrap();
        reordered.chunks.swap(0, different);
        assert!(load(&reordered, &raw, &pool).is_err());
        let mut forged = manifest.clone();
        forged.raw_digest = [0; 32];
        assert_eq!(load(&forged, &raw, &pool), Err(ChunkError::Digest));
        let mut oversized = manifest.clone();
        oversized.raw_bytes = MAX_RAW_BYTES + 1;
        assert_eq!(load(&oversized, &raw, &pool), Err(ChunkError::Length));
        assert_eq!(encode(b"", |_, _| Ok(())), Err(ChunkError::Length));
        assert_eq!(encode(&raw, |_, _| Err(ChunkError::Storage)), Err(ChunkError::Storage));
    }

    #[test]
    fn impossible_manifest_is_rejected_before_any_chunk_read() {
        let id = sha256(b"valid chunk");
        let forged = Manifest {
            raw_bytes: MAX_RAW_BYTES,
            raw_digest: id,
            chunks: vec![id],
        };
        assert_eq!(decode(&forged, id, |_| panic!("impossible manifest must not read storage")), Err(ChunkError::Length));
        assert_eq!(manifest_from_storage(MAX_RAW_BYTES, &id, &id), Err(ChunkError::Length));
        // A final short chunk is legal, including a one-byte whole row.
        for length in [1, MIN_CHUNK - 1, MIN_CHUNK, MAX_CHUNK, MAX_CHUNK + 1] {
            let raw = vec![17; length];
            let mut pool = BTreeMap::new();
            let manifest = save(&raw, &mut pool).unwrap();
            let ids: Vec<u8> = manifest.chunks.iter().flatten().copied().collect();
            assert_eq!(manifest_from_storage(length, &manifest.raw_digest, &ids).unwrap(), manifest);
            assert_eq!(load(&manifest, &raw, &pool).unwrap(), raw);
        }
    }

    #[test]
    fn impossible_suffix_is_rejected_before_reading_more_chunks() {
        let short = vec![17; MIN_CHUNK];
        let id = sha256(&short);
        let digest = [9; 32];
        let manifest = Manifest {
            raw_bytes: 2 * MAX_CHUNK,
            raw_digest: digest,
            chunks: vec![id, id],
        };
        let mut reads = 0;
        let result = decode(&manifest, digest, |_| {
            reads += 1;
            assert_eq!(reads, 1, "impossible suffix must not read another chunk");
            Ok(Some(short.clone()))
        });
        assert_eq!(result, Err(ChunkError::Length));
        assert_eq!(reads, 1);
    }

    #[test]
    fn large_workspace_edit_reuses_content_and_detects_missing_data() {
        let mut seed = 123u64;
        let mut raw: Vec<u8> = (0..7_452 * 1024).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 56) as u8
        }).collect();
        let mut pool = BTreeMap::new();
        let old = save(&raw, &mut pool).unwrap();
        let mut changed = raw.clone();
        changed.splice(12345..12345, *b"edit");
        let new = save(&changed, &mut pool).unwrap();
        let growth = pool.values().map(Vec::len).sum::<usize>() - raw.len();
        println!("large history bytes={} added={} chunks={}",raw.len(),growth,new.chunks.len());
        assert!(growth < 256 * 1024 && new.chunks.len() < 1024);
        assert_eq!(load(&old, &raw, &pool).unwrap(), raw);
        assert_eq!(load(&new, &changed, &pool).unwrap(), changed);
        let id = new.chunks[1];
        pool.get_mut(&id).unwrap()[0] ^= 1;
        let mut reads = 0;
        let result = decode(&new,sha256(&changed),|id| {reads += 1; Ok(pool.get(id).cloned())});
        assert_eq!(result, Err(ChunkError::Digest));
        assert_eq!(reads, 2, "stop at the first corrupt part");
        pool.remove(&id);
        assert_eq!(load(&new, &changed, &pool), Err(ChunkError::Missing));
        raw.truncate(SMALL_LIMIT);
        for n in [0,1] {
            if n == 1 {raw.push(1);}
            let m = save(&raw,&mut pool).unwrap();
            assert_eq!(load(&m,&raw,&pool).unwrap(),raw);
        }
    }

    #[test]
    fn chunk_boundaries_match_the_original_on_disk_format() {
        let mut seed = 123u64;
        let bytes: Vec<u8> = (0..262144).map(|_| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 56) as u8
        }).collect();
        for len in [1, 255, 256, 257, 2047, 2048, 2049, bytes.len()] {
            let raw = &bytes[..len];
            // Reference the original full rolling hash, including the prefix.
            let mut hash = 0u64;
            let mut start = 0;
            let mut expected = Vec::new();
            for (i, &byte) in raw.iter().enumerate() {
                hash = (hash << 1).wrapping_add(gear(byte));
                let size = i + 1 - start;
                if size == 2048 || (size >= 256 && hash & 511 == 0) || i + 1 == len {
                    expected.push(sha256(&raw[start..=i]));
                    hash = 0;
                    start = i + 1;
                }
            }
            let actual = encode(raw, |_, _| Ok(())).unwrap();
            assert_eq!(actual.chunks, expected);
        }
    }

    #[test]
    fn android_write_plan_covers_exact_original_bytes_and_requires_row_envelope() {
        let raw = fixture(7, &"知识".repeat(1500));
        let prefix = "gridtimer-snapshot-envelope-v1\0snapshot_history\x001\0owner\x0015\x007\x001\x0099\0";
        let hex = |value: ChunkId| value.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let expected = hex(sha256(&raw));
        let envelope = hex(sha256(&[prefix.as_bytes(), &raw].concat()));
        let plan = authenticated_chunk_plan(&raw, prefix, &expected, &envelope, 15).unwrap();
        assert_eq!(u32::from_le_bytes(plan[..4].try_into().unwrap()) as usize, raw.len());
        assert_eq!(&plan[4..36], sha256(&raw).as_slice());
        let count = u32::from_le_bytes(plan[36..40].try_into().unwrap()) as usize;
        assert_eq!(plan.len(), 40 + count * 34);
        let mut offset = 0;
        for entry in plan[40..].chunks_exact(34) {
            let size = u16::from_le_bytes(entry[..2].try_into().unwrap()) as usize;
            assert!((1..=MAX_CHUNK).contains(&size));
            assert_eq!(&entry[2..], sha256(&raw[offset..offset + size]).as_slice());
            offset += size;
        }
        assert_eq!(offset, raw.len());
        assert!(authenticated_chunk_plan(&raw, prefix, &expected, "", 15).is_none());
        assert!(authenticated_chunk_plan(&raw, prefix, &expected, &envelope, 14).is_none());
        assert!(authenticated_chunk_plan(&raw, &prefix.replace("owner", "other"), &expected, &envelope, 15).is_none());
        let mut corrupt = raw.clone();
        corrupt[10] ^= 1;
        assert!(authenticated_chunk_plan(&corrupt, prefix, &expected, &envelope, 15).is_none());
    }

    #[test]
    fn stored_manifest_recovery_checks_workspace_and_every_byte_before_returning() {
        let raw = fixture(7, &"知识😀".repeat(1500));
        let prefix = "gridtimer-snapshot-envelope-v1\0snapshot_history\x001\0owner\x0015\x007\x001\x0099\0";
        let hex = |value: ChunkId| value.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let expected = hex(sha256(&raw));
        let envelope = hex(sha256(&[prefix.as_bytes(), &raw].concat()));
        let mut pool = BTreeMap::new();
        let written = save(&raw, &mut pool).unwrap();
        let ids: Vec<u8> = written.chunks.iter().flatten().copied().collect();
        let manifest = manifest_from_storage(raw.len(), &written.raw_digest, &ids).unwrap();
        let read = |owner: &str, id: &ChunkId| {
            assert_eq!(owner, "owner");
            Ok(pool.get(id).cloned())
        };
        assert_eq!(restore_authenticated_history(&manifest, prefix, &expected, &envelope, 15, read).unwrap(), raw);
        assert!(manifest_from_storage(raw.len(), &written.raw_digest, &ids[..ids.len()-1]).is_err());
        assert!(manifest_from_storage(MAX_RAW_BYTES+1, &written.raw_digest, &ids).is_err());
        assert!(restore_authenticated_history(&manifest, prefix, &expected, "", 15, |_,_| panic!("unsealed row must not read chunks")).is_err());
        assert!(restore_authenticated_history(&manifest, prefix, &"00".repeat(32), &envelope, 15, |_,_| panic!("wrong digest must not read chunks")).is_err());
        assert!(restore_authenticated_history(&manifest, &prefix.replace("owner", "other"), &expected, &envelope, 15, |owner,id| {
            assert_eq!(owner, "other");
            Ok(pool.get(id).cloned()) // even a faulty lookup cannot authorize a different row
        }).is_err());
        assert!(restore_authenticated_history(&manifest, prefix, &expected, &envelope, 15, |_,_| Ok(None)).is_err());
        assert!(restore_authenticated_history(&manifest, prefix, &expected, &envelope, 15, |_,id| {
            let mut bytes = pool[id].clone();
            bytes[0] ^= 1;
            Ok(Some(bytes))
        }).is_err());
    }

    #[test]
    fn recovery_recomputes_the_full_row_digest_and_checks_the_json_schema() {
        let prefix = "gridtimer-snapshot-envelope-v1\0snapshot_history\x001\0owner\x0015\x007\x001\x0099\0";
        let hex = |value: ChunkId| value.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let mut pool = BTreeMap::new();
        let raw = fixture(7, &"知识".repeat(1500));
        let mut manifest = save(&raw, &mut pool).unwrap();
        let envelope = hex(sha256(&[prefix.as_bytes(), &raw].concat()));
        let get = |id: &ChunkId| Ok(pool.get(id).cloned());
        // The row and manifest agree, every chunk is authentic, and even the
        // envelope is valid. Only a full payload check can detect this forgery.
        manifest.raw_digest[0] ^= 1;
        let forged = manifest.raw_digest;
        assert_eq!(decode(&manifest, forged, get), Err(ChunkError::Digest));
        assert_eq!(
            restore_authenticated_history(&manifest, prefix, &hex(forged), &envelope, 15, |_, id| get(id)),
            Err(ChunkError::Digest),
        );

        // Correct hashes and a supported row header cannot authorize future JSON.
        let future = br#"{"schemaVersion":16}"#;
        let manifest = save(future, &mut pool).unwrap();
        let envelope = hex(sha256(&[prefix.as_bytes(), future].concat()));
        assert_eq!(
            restore_authenticated_history(
                &manifest, prefix, &hex(manifest.raw_digest), &envelope, 15, |_, id| Ok(pool.get(id).cloned()),
            ),
            Err(ChunkError::Digest),
        );
    }

    #[test]
    fn insertion_resynchronizes_unchanged_suffix_and_restores_exact_bytes() {
        let mut seed = 29u32;
        let raw = (0..32768).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 24) as u8
        }).collect::<Vec<_>>();
        let mut pool = BTreeMap::new();
        let a = save(&raw, &mut pool).unwrap();
        let mut changed = raw.clone();
        changed.splice(100..100, b"extra".iter().copied());
        let b = save(&changed, &mut pool).unwrap();
        let shared = b.chunks.iter().filter(|id| a.chunks.contains(id)).count();
        assert!(shared > b.chunks.len() / 2);
        assert_eq!(load(&a, &raw, &pool).unwrap(), raw);
        assert_eq!(load(&b, &changed, &pool).unwrap(), changed);
    }
}
