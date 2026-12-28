// 3.0.3.148 - 保持原有 JNI 和存储接口，分块算法独立编译。
pub use gridtimer_history::{
    decode, encode, manifest_from_storage, sha256, ChunkError, ChunkId, Manifest, MAX_RAW_BYTES,
};
use gridtimer_history::{
    decode_with_row_check, geometry, valid_chunk_count, visit_chunks, MAX_CHUNK, MIN_CHUNK,
};

#[path = "android_recent_history.rs"]
mod recent;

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
#[path = "history_codec/test_support.rs"]
mod history_test_support;

#[cfg(test)]
mod tests {
    use super::*;
    use super::history_test_support::{fixture, save};
    use std::collections::BTreeMap;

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
}
