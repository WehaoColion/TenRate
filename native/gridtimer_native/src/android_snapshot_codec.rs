// 3.0.3.150 - 在原行校验通过后提供有界的迁移读取。
// v3.0.2.10 - Seal and recover Android history with bounded decoding.
use crate::android_snapshot_verifier::verify_snapshot;
use base64::{engine::general_purpose::STANDARD, Engine};
use flate2::{write::ZlibEncoder, Compression, Decompress, FlushDecompress, Status};
use jni::objects::{JByteArray, JClass, JString, ReleaseMode};
use jni::sys::{jboolean, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use ring::hmac;
use std::io::Write;

const MARKER: &[u8] = b"!gridtimer-history-v1:";
const DOMAIN: &[u8] = b"gridtimer-history-authenticated-content-v1\0";
const MAX_RAW: usize = 128 * 1024 * 1024;
const MAX_COMPRESSED: usize = MAX_RAW + 1024 * 1024;
const MAX_PREFIX: usize = 16 * 1024;
const HEADER_LEN: usize = 20;
const INFLATE_CHUNK: usize = 32 * 1024;
const TAG_LEN: usize = 32;
const MAX_BINARY: usize = HEADER_LEN + MAX_PREFIX + 128 + MAX_COMPRESSED + TAG_LEN;
const MAX_ENCODED: usize = MAX_BINARY.div_ceil(3) * 4;

pub fn is_packed(raw: &[u8]) -> bool {
    raw.starts_with(MARKER)
}

fn history_prefix(prefix: &str, supported: i32) -> bool {
    prefix.len() <= MAX_PREFIX
        && supported >= 0
        && crate::android_snapshot_verifier::snapshot_table(prefix, supported)
            == Some("snapshot_history")
}

fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.as_bytes().iter().all(u8::is_ascii_hexdigit)
}

fn tag(bytes: &[u8], key: &[u8]) -> hmac::Tag {
    let mut context = hmac::Context::with_key(&hmac::Key::new(hmac::HMAC_SHA256, key));
    context.update(DOMAIN);
    context.update(bytes);
    context.sign()
}

struct Packed {
    // Domain and decoded payload share one allocation, so authentication can
    // borrow the complete message instead of copying every retained snapshot.
    authenticated_bytes: Vec<u8>,
    raw_len: usize,
    sealed_supported: i32,
    prefix_end: usize,
    digest_end: usize,
    envelope_end: usize,
    payload_end: usize,
}

impl Packed {
    fn parse(encoded: &[u8]) -> Option<Self> {
        let encoded = encoded.strip_prefix(MARKER)?;
        if encoded.len() > MAX_ENCODED {
            return None;
        }
        // Decode whole Base64 quanta covering the header before allocating for the frame.
        const GROUPS: usize = HEADER_LEN.div_ceil(3);
        let mut header = [0; GROUPS * 3];
        STANDARD
            .decode_slice(encoded.get(..GROUPS * 4)?, &mut header)
            .ok()?;
        let raw_len = u32::from_le_bytes(header[0..4].try_into().ok()?) as usize;
        let sealed_supported = i32::from_le_bytes(header[4..8].try_into().ok()?);
        let prefix_len = u32::from_le_bytes(header[8..12].try_into().ok()?) as usize;
        let digest_len = u16::from_le_bytes(header[12..14].try_into().ok()?) as usize;
        let envelope_len = u16::from_le_bytes(header[14..16].try_into().ok()?) as usize;
        let payload_len = u32::from_le_bytes(header[16..20].try_into().ok()?) as usize;
        if raw_len == 0
            || raw_len > MAX_RAW
            || sealed_supported < 0
            || prefix_len == 0
            || prefix_len > MAX_PREFIX
            || digest_len != 64
            || !matches!(envelope_len, 0 | 64)
            || payload_len == 0
            || payload_len > MAX_COMPRESSED
        {
            return None;
        }
        let prefix_end = HEADER_LEN + prefix_len;
        let digest_end = prefix_end + digest_len;
        let envelope_end = digest_end + envelope_len;
        let payload_end = envelope_end + payload_len;
        let frame_len = payload_end + TAG_LEN;
        if encoded.len() != base64::encoded_len(frame_len, true)? {
            return None;
        }
        let mut authenticated_bytes = Vec::new();
        authenticated_bytes
            .try_reserve_exact(DOMAIN.len() + base64::decoded_len_estimate(encoded.len()))
            .ok()?;
        authenticated_bytes.extend_from_slice(DOMAIN);
        STANDARD
            .decode_vec(encoded, &mut authenticated_bytes)
            .ok()?;
        if authenticated_bytes.len() != DOMAIN.len() + frame_len {
            return None;
        }
        let packed = Self {
            authenticated_bytes,
            raw_len,
            sealed_supported,
            prefix_end,
            digest_end,
            envelope_end,
            payload_end,
        };
        if !history_prefix(packed.prefix()?, sealed_supported)
            || !valid_digest(packed.expected()?)
            || !(packed.envelope()?.is_empty() || valid_digest(packed.envelope()?))
        {
            return None;
        }
        Some(packed)
    }

    fn bytes(&self) -> &[u8] {
        &self.authenticated_bytes[DOMAIN.len()..]
    }

    fn prefix(&self) -> Option<&str> {
        std::str::from_utf8(&self.bytes()[HEADER_LEN..self.prefix_end]).ok()
    }

    fn expected(&self) -> Option<&str> {
        std::str::from_utf8(&self.bytes()[self.prefix_end..self.digest_end]).ok()
    }

    fn envelope(&self) -> Option<&str> {
        std::str::from_utf8(&self.bytes()[self.digest_end..self.envelope_end]).ok()
    }

    fn authenticated(&self, key: &[u8]) -> bool {
        if key.len() != 32 {
            return false;
        }
        // ring performs the authentication comparison in constant time. The domain
        // is part of the authenticated message, including on the verification side.
        hmac::verify(
            &hmac::Key::new(hmac::HMAC_SHA256, key),
            &self.authenticated_bytes[..DOMAIN.len() + self.payload_end],
            &self.bytes()[self.payload_end..],
        )
        .is_ok()
    }

    fn matches_row(&self, prefix: &str, expected: &str, envelope: &str) -> bool {
        self.prefix() == Some(prefix)
            && self.expected() == Some(expected)
            && self.envelope() == Some(envelope)
    }

    /// Deliver only bytes produced by one complete zlib stream of the declared length.
    fn inflate_chunks(&self, mut accept: impl FnMut(&[u8]) -> Option<()>) -> Option<()> {
        let payload = &self.bytes()[self.envelope_end..self.payload_end];
        let mut decoder = Decompress::new(true);
        let mut chunk = [0; INFLATE_CHUNK];
        loop {
            let input = decoder.total_in() as usize;
            let output = decoder.total_out() as usize;
            // One extra byte distinguishes an overlong stream from its final checksum.
            let room = chunk.len().min(self.raw_len - output + 1);
            let status = decoder
                .decompress(&payload[input..], &mut chunk[..room], FlushDecompress::None)
                .ok()?;
            let consumed = decoder.total_in() as usize;
            let produced = decoder.total_out() as usize;
            if produced > self.raw_len {
                return None;
            }
            if produced > output {
                accept(&chunk[..produced - output])?;
            }
            if status == Status::StreamEnd {
                return (consumed == payload.len() && produced == self.raw_len).then_some(());
            }
            if input == consumed && output == produced {
                return None;
            }
        }
    }

    fn decode_verified(&self, supported: i32) -> Option<String> {
        if self.sealed_supported > supported || supported < 0 {
            return None;
        }
        let mut raw = Vec::new();
        self.inflate_chunks(|chunk| {
            let needed = raw.len() + chunk.len();
            if needed > raw.capacity() {
                let capacity = needed.max(raw.capacity() * 2).min(self.raw_len);
                raw.try_reserve_exact(capacity - raw.len()).ok()?;
            }
            raw.extend_from_slice(chunk);
            Some(())
        })?;
        if !verify_snapshot(
            &raw,
            self.prefix()?,
            self.expected()?,
            self.envelope()?,
            supported,
        ) {
            return None;
        }
        String::from_utf8(raw).ok()
    }
}

/// Read only a stored frame bound to this particular database row. Neither
/// a cached key nor the queue encoding can authorize a migration.
pub(super) fn decode_for_sharing(
    stored: &[u8], prefix: &str, expected: &str, envelope: &str, supported: i32,
    limit: usize,
) -> Option<Vec<u8>> {
    let frame = Packed::parse(stored)?;
    if frame.raw_len > limit || !frame.matches_row(prefix, expected, envelope) {
        return None;
    }
    Some(frame.decode_verified(supported)?.into_bytes())
}

/// Only verified history is packed. Current rows remain plain JSON. A successful
/// seal binds the exact original bytes, all row metadata and schema support floor.
pub fn seal(
    raw: &[u8],
    prefix: &str,
    expected: &str,
    envelope: &str,
    supported: i32,
    key: &[u8],
) -> Option<String> {
    seal_at_level(raw, prefix, expected, envelope, supported, key, Compression::fast())
}

fn seal_at_level(
    raw: &[u8],
    prefix: &str,
    expected: &str,
    envelope: &str,
    supported: i32,
    key: &[u8],
    level: Compression,
) -> Option<String> {
    if key.len() != 32
        || raw.is_empty()
        || raw.len() > MAX_RAW
        || !history_prefix(prefix, supported)
        || !valid_digest(expected)
        || !(envelope.is_empty() || valid_digest(envelope))
        || !verify_snapshot(raw, prefix, expected, envelope, supported)
    {
        return None;
    }
    let payload_start = HEADER_LEN + prefix.len() + expected.len() + envelope.len();
    let mut bytes = Vec::with_capacity(payload_start);
    bytes.extend_from_slice(&(raw.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&supported.to_le_bytes());
    bytes.extend_from_slice(&(prefix.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(expected.len() as u16).to_le_bytes());
    bytes.extend_from_slice(&(envelope.len() as u16).to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(prefix.as_bytes());
    bytes.extend_from_slice(expected.as_bytes());
    bytes.extend_from_slice(envelope.as_bytes());
    let mut encoder = ZlibEncoder::new(bytes, level);
    encoder.write_all(raw).ok()?;
    let mut bytes = encoder.finish().ok()?;
    let payload_len = bytes.len() - payload_start;
    if payload_len > MAX_COMPRESSED {
        return None;
    }
    bytes[16..20].copy_from_slice(&(payload_len as u32).to_le_bytes());
    bytes.extend_from_slice(tag(&bytes, key).as_ref());
    let mut encoded = String::new();
    encoded
        .try_reserve_exact(MARKER.len() + base64::encoded_len(bytes.len(), true)?)
        .ok()?;
    encoded.push_str(std::str::from_utf8(MARKER).ok()?);
    STANDARD.encode_string(bytes, &mut encoded);
    // Check the final stored representation against the already verified original.
    let packed = Packed::parse(encoded.as_bytes())?;
    if packed.sealed_supported != supported
        || packed.raw_len != raw.len()
        || !packed.matches_row(prefix, expected, envelope)
        || !packed.authenticated(key)
    {
        return None;
    }
    let mut remaining = raw;
    packed.inflate_chunks(|chunk| {
        remaining = remaining.strip_prefix(chunk)?;
        Some(())
    })?;
    remaining.is_empty().then_some(encoded)
}

/// Every startup authenticates actual compressed bytes. A missing key merely
/// disables this shortcut; it never strands a snapshot that passes original checks.
pub fn verify(
    packed: &[u8],
    prefix: &str,
    expected: &str,
    envelope: &str,
    supported: i32,
    key: &[u8],
) -> bool {
    let Some(packed) = Packed::parse(packed) else {
        return false;
    };
    if packed.sealed_supported > supported || !packed.matches_row(prefix, expected, envelope) {
        return false;
    }
    packed.authenticated(key) || packed.decode_verified(supported).is_some()
}

/// Recovery always validates the decompressed original, even with a valid receipt.
/// This preserves original payload/envelope checks and independently checks codec IO.
pub fn decode(packed: &str, _key: &[u8], supported: i32) -> Option<String> {
    decode_bounded(packed, supported, MAX_RAW)
}

fn decode_bounded(packed: &str, supported: i32, limit: usize) -> Option<String> {
    let frame = Packed::parse(packed.as_bytes())?;
    if frame.raw_len > limit { return None; }
    frame.decode_verified(supported)
}

fn verify_range(
    buffer: &[u8],
    length: i32,
    prefix: &str,
    expected: &str,
    envelope: &str,
    supported: i32,
    key: &[u8],
) -> bool {
    usize::try_from(length)
        .ok()
        .and_then(|length| buffer.get(..length))
        .is_some_and(|packed| verify(packed, prefix, expected, envelope, supported, key))
}

fn clear_jni_exception(env: &mut JNIEnv<'_>) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

// The persisted encoded frame is ASCII. Include its marker, Base64 and
// authentication overhead when deciding whether it actually saves bytes.
fn seal_for_storage(
    raw: &[u8], prefix: &str, expected: &str, envelope: &str, supported: i32, key: &[u8],
) -> Option<String> {
    seal(raw, prefix, expected, envelope, supported, key).filter(|packed| packed.len() < raw.len())
}

// Idle or explicit storage maintenance only. Refuse oversized, unsealed, mismatched,
// or already densely encoded rows rather than spending CPU on the save path.
fn repack_for_maintenance(stored: &str, prefix: &str, expected: &str, envelope: &str,
    supported: i32, key: &[u8]) -> Option<String> {
    if !(1024..=2 * 1024 * 1024).contains(&stored.len()) || !valid_digest(envelope) { return None; }
    let old = Packed::parse(stored.as_bytes())?;
    if old.raw_len > 2 * 1024 * 1024 || old.sealed_supported > supported
        || !old.matches_row(prefix, expected, envelope) || !old.authenticated(key) { return None; }
    // RFC 1950 FLEVEL is solely a skip hint on an authenticated frame.
    // It must never authorize reading or rewriting content.
    if old.bytes().get(old.envelope_end..old.payload_end)?.get(1)? >> 6 >= 2 { return None; }
    let raw = old.decode_verified(supported)?;
    let packed = seal_at_level(raw.as_bytes(), prefix, expected, envelope,
        old.sealed_supported, key, Compression::default())?;
    // No replacement unless the actual ASCII frame (marker, metadata, tag and
    // Base64 included) saves at least 256 bytes and 5% of its old size.
    let saving = stored.len().checked_sub(packed.len())?;
    (saving >= 256 && saving >= stored.len().div_ceil(20)).then_some(packed)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativeSeal(
    mut env: JNIEnv,
    _class: JClass,
    raw: JString,
    prefix: JString,
    expected: JString,
    envelope: JString,
    supported: i32,
    key: JByteArray,
) -> jstring {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let raw = env.get_string(&raw).map(String::from).ok()?;
        let prefix = env.get_string(&prefix).map(String::from).ok()?;
        let expected = env.get_string(&expected).map(String::from).ok()?;
        let envelope = env.get_string(&envelope).map(String::from).ok()?;
        let key = env.convert_byte_array(&key).ok()?;
        let packed = seal_for_storage(
            raw.as_bytes(),
            &prefix,
            &expected,
            &envelope,
            supported,
            &key,
        )?;
        env.new_string(packed).ok().map(JString::into_raw)
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut());
    clear_jni_exception(&mut env);
    result
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativeRepackHistory(
    mut env: JNIEnv,
    _class: JClass,
    stored: JString,
    prefix: JString,
    expected: JString,
    envelope: JString,
    supported: i32,
    key: JByteArray,
) -> jstring {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let stored = env.get_string(&stored).map(String::from).ok()?;
        let prefix = env.get_string(&prefix).map(String::from).ok()?;
        let expected = env.get_string(&expected).map(String::from).ok()?;
        let envelope = env.get_string(&envelope).map(String::from).ok()?;
        let key = env.convert_byte_array(&key).ok()?;
        let packed = repack_for_maintenance(
            &stored,
            &prefix,
            &expected,
            &envelope,
            supported,
            &key,
        )?;
        env.new_string(packed).ok().map(JString::into_raw)
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut());
    clear_jni_exception(&mut env);
    result
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativeDecode(
    mut env: JNIEnv,
    _class: JClass,
    packed: JString,
    supported: i32,
    _key: JByteArray,
    max_raw_bytes: i32,
) -> jstring {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let packed = env.get_string(&packed).map(String::from).ok()?;
        let limit = usize::try_from(max_raw_bytes).ok()?;
        env.new_string(decode_bounded(&packed, supported, limit)?)
            .ok()
            .map(JString::into_raw)
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut());
    clear_jni_exception(&mut env);
    result
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativeVerifyPacked(
    mut env: JNIEnv,
    _class: JClass,
    payload: JByteArray,
    length: i32,
    prefix: JString,
    expected: JString,
    envelope: JString,
    supported: i32,
    key: JByteArray,
) -> jboolean {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let prefix = env.get_string(&prefix).map(String::from).ok()?;
        let expected = env.get_string(&expected).map(String::from).ok()?;
        let envelope = env.get_string(&envelope).map(String::from).ok()?;
        let key = env.convert_byte_array(&key).ok()?;
        // SAFETY: callers keep this buffer exclusively owned until return. The
        // array guard releases the VM copy before their pool can recycle it.
        let bytes = unsafe { env.get_array_elements(&payload, ReleaseMode::NoCopyBack) }.ok()?;
        let buffer = unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast(), bytes.len()) };
        Some(verify_range(
            buffer, length, &prefix, &expected, &envelope, supported, &key,
        ))
    }))
    .ok()
    .flatten()
    .unwrap_or(false);
    clear_jni_exception(&mut env);
    if result {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::digest::{digest, SHA256};

    const KEY: [u8; 32] = [7; 32];

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    fn metadata(raw: &[u8], schema: i32) -> (String, String, String) {
        let prefix = format!(
            "gridtimer-snapshot-envelope-v1\0snapshot_history\x001\0owner\0{schema}\x007\x002\x0099\0"
        );
        let expected = hex(digest(&SHA256, raw).as_ref());
        let envelope = hex(digest(&SHA256, &[prefix.as_bytes(), raw].concat()).as_ref());
        (prefix, expected, envelope)
    }

    fn encoded(bytes: &[u8]) -> String {
        format!(
            "{}{}",
            std::str::from_utf8(MARKER).unwrap(),
            STANDARD.encode(bytes)
        )
    }

    fn fixture(raw: &[u8]) -> (String, String, String, String) {
        let (prefix, expected, envelope) = metadata(raw, 15);
        let packed = seal(raw, &prefix, &expected, &envelope, 15, &KEY).unwrap();
        (packed, prefix, expected, envelope)
    }

    // A synthetic, highly repetitive note. Exercise the *existing* chunk cost
    // gate: otherwise a codec-only saving need never reach the Android adapter.
    fn manual_fixture() -> String {
        let common = (0..9).map(|i| format!("{i:03}-{:x}:", (i * 3 + 17) % 31)).collect::<String>();
        format!(r#"{{"schemaVersion":15,"notes":[{{"id":"n1","title":"复盘","text":"{}"}}]}}"#,
            vec![common.as_str(); 3703].join(" / "))
    }

    #[test]
    fn manual_repacking_uses_existing_format_and_preserves_security_and_limits() {
        let raw = manual_fixture();
        let (stored, prefix, expected, envelope) = fixture(raw.as_bytes());
        let candidate = |s: &str,p: &str,e: &str,f: &str,key: &[u8]| repack_for_maintenance(s,p,e,f,15,key);
        let compact = candidate(&stored, &prefix,&expected,&envelope,&KEY).unwrap();
        let chunk_plan = crate::android_history_chunks::authenticated_chunk_plan(
            raw.as_bytes(), &prefix, &expected, &envelope, 15).unwrap();
        assert!(stored.len() <= chunk_plan.len()+128, "existing chunk representation must be rejected");
        assert!(stored.len() >= compact.len() + 1024 && compact.len() * 8 <= stored.len() * 7);
        assert!(verify(compact.as_bytes(), &prefix, &expected, &envelope, 15, &KEY));
        assert_eq!(decode(&compact, &[], 15).as_deref(), Some(raw.as_str()));
        assert!(candidate(&compact,&prefix,&expected,&envelope,&KEY).is_none());
        assert!(candidate(&stored,&prefix.replace("owner","other"),&expected,&envelope,&KEY).is_none());
        assert!(candidate(&stored,&prefix,&expected,&"0".repeat(64),&KEY).is_none());
        assert!(candidate(&stored,&prefix,&expected,&envelope,&[15;32]).is_none());
        assert!(candidate(&stored,&prefix,&expected,"",&KEY).is_none());
        assert!(repack_for_maintenance(&stored,&prefix,&expected,&envelope,14,&KEY).is_none());
        let tiny = fixture(br#"{"schemaVersion":15,"notes":[]}"#);
        assert!(candidate(&tiny.0,&tiny.1,&tiny.2,&tiny.3,&KEY).is_none());
        let mut bytes = Packed::parse(stored.as_bytes()).unwrap().bytes().to_vec();
        *bytes.last_mut().unwrap() ^= 1;
        assert!(candidate(&encoded(&bytes),&prefix,&expected,&envelope,&KEY).is_none());
        let too_large = format!(r#"{{"schemaVersion":15,"padding":"{}"}}"#,raw.repeat(10).replace('"',"x"));
        let (s,p,e,f) = fixture(too_large.as_bytes());
        assert!(candidate(&s,&p,&e,&f,&KEY).is_none());
    }

    #[test]
    fn maintenance_sqlite_keeps_every_version_and_rolls_back_before_commit() {
        use rusqlite::{params, Connection};
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch("PRAGMA page_size=4096; CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY, workspace_key TEXT NOT NULL, sha256 TEXT, envelope_sha256 TEXT, storage_encoding INTEGER, app_data_json TEXT);CREATE TABLE current_snapshot(payload BLOB);INSERT INTO current_snapshot VALUES(X'010203');CREATE TABLE attachments(payload BLOB);INSERT INTO attachments VALUES(X'FF0011');").unwrap();
        let raw = manual_fixture();
        let digest = hex(ring::digest::digest(&SHA256,raw.as_bytes()).as_ref());
        let mut rows=Vec::new();
        for id in 1..=32 {
            let owner=if id%2==0 {"owner-a"} else {"owner-b"};
            let p=format!("gridtimer-snapshot-envelope-v1\0snapshot_history\0{id}\0{owner}\x0015\x007\x002\x0099\0");
            let f=hex(ring::digest::digest(&SHA256,&[p.as_bytes(),raw.as_bytes()].concat()).as_ref());
            let old=seal(raw.as_bytes(),&p,&digest,&f,15,&KEY).unwrap();
            db.execute("INSERT INTO snapshot_history VALUES(?1,?2,?3,?4,1,?5)",params![id,owner,digest,f,old]).unwrap();
            rows.push((id,owner,p,f,old));
        }
        db.execute_batch("VACUUM").unwrap();
        let pages=|c:&Connection| c.query_row("PRAGMA page_count",[],|r|r.get::<_,i64>(0)).unwrap();
        let before=pages(&db);
        let start=std::time::Instant::now();
        let mut old_bytes=0;
        let mut new_bytes=0;
        const UPDATE:&str="UPDATE snapshot_history SET app_data_json=?1 WHERE id=?2 AND workspace_key=?3 AND storage_encoding=1 AND sha256=?4 AND envelope_sha256=?5 AND app_data_json=?6";
        for (id,owner,p,f,old) in &rows {
            let new=repack_for_maintenance(old,p,&digest,f,15,&KEY).unwrap();
            old_bytes+=old.len(); new_bytes+=new.len();
            if *id==1 {
                let tx=db.transaction().unwrap();
                assert_eq!(tx.execute(UPDATE,params![new,id,"other",digest,f,old]).unwrap(),0);
                assert_eq!(tx.execute(UPDATE,params![new,id,owner,digest,f,old]).unwrap(),1);
                tx.rollback().unwrap();
            }
            let tx=db.transaction().unwrap();
            assert_eq!(tx.execute(UPDATE,params![new,id,owner,digest,f,old]).unwrap(),1);
            let data=tx.query_row("SELECT app_data_json FROM snapshot_history WHERE id=?1 AND workspace_key=?2",
                params![id,owner],|r|r.get::<_,String>(0)).unwrap();
            assert_eq!(new,data);
            assert_eq!(decode(&data,&[],15).as_deref(),Some(raw.as_str()));
            tx.commit().unwrap();
        }
        let elapsed=start.elapsed();
        db.execute_batch("VACUUM").unwrap();
        let after=pages(&db);
        assert!(after<before);
        assert_eq!(db.query_row("SELECT count(*) FROM snapshot_history",[],|r|r.get::<_,i64>(0)).unwrap(),32);
        assert_eq!(db.query_row("SELECT hex(payload) FROM current_snapshot",[],|r|r.get::<_,String>(0)).unwrap(),"010203");
        assert_eq!(db.query_row("SELECT hex(payload) FROM attachments",[],|r|r.get::<_,String>(0)).unwrap(),"FF0011");
        assert_eq!(db.query_row("PRAGMA integrity_check",[],|r|r.get::<_,String>(0)).unwrap(),"ok");
        println!("manual packed rows=32 raw per row={} total frame bytes {old_bytes}->{new_bytes}, compacted DB pages {before}->{after}, rewrite + readback {elapsed:?}",raw.len());
    }

    #[test]
    fn maintenance_decode_checks_the_original_byte_length_before_inflation() {
        let raw = format!(r#"{{"schemaVersion":15,"notes":[],"padding":"{}"}}"#, "汉".repeat(8192));
        let (packed, _, _, _) = fixture(raw.as_bytes());
        assert!(decode_bounded(&packed, 15, raw.len() - 1).is_none());
        assert_eq!(decode_bounded(&packed, 15, raw.len()).as_deref(), Some(raw.as_str()));
    }

    #[test]
    fn android_storage_does_not_expand_an_incompressible_raw_snapshot() {
        let mut state = 0x7112_ab3d_u32;
        let noise: String = (0..16384).map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            const PRINTABLE: &[u8] = b"!#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_`abcdefghijklmnopqrstuvwxyz{|}~";
            PRINTABLE[state as usize % PRINTABLE.len()] as char
        }).collect();
        let raw = format!(r#"{{"schemaVersion":15,"notes":[],"noise":"{noise}"}}"#);
        let (prefix, expected, envelope) = metadata(raw.as_bytes(), 15);
        let expanded = seal(raw.as_bytes(), &prefix, &expected, &envelope, 15, &KEY).unwrap();
        assert!(expanded.len() >= raw.len(), "{} vs {}", expanded.len(), raw.len());
        assert!(seal_for_storage(raw.as_bytes(), &prefix, &expected, &envelope, 15, &KEY).is_none());
        assert_eq!(decode(&expanded, &KEY, 15).as_deref(), Some(raw.as_str()));
        let raw = format!(r#"{{"schemaVersion":15,"notes":[],"text":"{}"}}"#, "保留附件和可恢复版本".repeat(800));
        let (prefix, expected, envelope) = metadata(raw.as_bytes(), 15);
        let effective = seal_for_storage(raw.as_bytes(), &prefix, &expected, &envelope, 15, &KEY).unwrap();
        assert!(effective.len() < raw.len());
        assert_eq!(decode(&effective, &[], 15).as_deref(), Some(raw.as_str()));
        assert!(seal_for_storage(raw.as_bytes(), &prefix, &expected, &"0".repeat(64), 15, &KEY).is_none());
    }

    #[test]
    fn sealed_v1_reads_large_manual_history_without_a_marker_or_key() {
        const MIB: usize = 1024 * 1024;
        for wanted in [2 * MIB + 1, 4 * MIB] {
            let start = r#"{"schemaVersion":15,"notes":[],"padding":""#;
            let end = r#""}"#;
            let available = wanted - start.len() - end.len();
            let raw = format!("{start}{}{}{end}", "汉".repeat(available / 3), "x".repeat(available % 3));
            assert_eq!(raw.len(), wanted);
            let (packed, prefix, digest, envelope) = fixture(raw.as_bytes());
            assert!(packed.len() + 4096 < wanted);
            assert!(verify(packed.as_bytes(), &prefix, &digest, &envelope, 15, &KEY));
            assert!(decode_bounded(&packed, 15, wanted - 1).is_none());
            assert_eq!(decode(&packed, &[], 15).as_deref(), Some(raw.as_str()));
            assert_eq!(decode_bounded(&packed, 15, 4 * MIB).as_deref(), Some(raw.as_str()));
            let wrong_owner = prefix.replace("owner", "someone-else");
            assert!(!verify(packed.as_bytes(), &wrong_owner, &digest, &envelope, 15, &KEY));
        }
    }

    #[test]
    fn history_written_by_3_0_2_9_recovers_after_key_loss() {
        // Produced by the 3.0.2.9 writer for this row and KEY.
        let stored = concat!(
            "!gridtimer-history-v1:HwAAAA8AAABCAAAAQABAACcAAABncmlkdGltZXItc25hcHNob3Qt",
            "ZW52ZWxvcGUtdjEAc25hcHNob3RfaGlzdG9yeQAxAG93bmVyADE1ADcAMgA5OQAyNmZiODhh",
            "OWFlNWYzNTRhZGU1ZTM5MWMxYzJlY2UwNTk1MzM2MmY4NDEwNDIzMmQ4OTZkYjQwY2RkMzE4",
            "Y2EwMjUyMDcyNjkzZWZhZGYzNmQyYWJjNjFlM2U1YTcwYWRiNWNiYTYwMGQzNWVhZjQ1M2Y4",
            "YzY5YzI5MDdiOWM3Y3gBq1YqTs5IzU0MSy0qzszPU7IyNNVRyssvSS1WsoqOrQUAsQQKvw1b",
            "NS+qGu8j08UN4JxjUziTrcRhBkQch6R6oVaTLCIn"
        );
        let raw = r#"{"schemaVersion":15,"notes":[]}"#;
        let (prefix, digest, envelope) = metadata(raw.as_bytes(), 15);
        assert!(Packed::parse(stored.as_bytes())
            .unwrap()
            .authenticated(&KEY));
        assert!(verify(
            stored.as_bytes(),
            &prefix,
            &digest,
            &envelope,
            15,
            &KEY
        ));
        assert_eq!(decode(stored, &[], 15).as_deref(), Some(raw));
    }

    #[test]
    #[ignore = "Opt-in host microbenchmark; not a device startup latency assertion"]
    fn startup_authentication_copy_benchmark() {
        use std::{hint::black_box, time::Instant};
        let mut state = 7u64;
        let values: Vec<_> = (0..16384)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state.to_string()
            })
            .collect();
        let raw = serde_json::json!({"schemaVersion":15,"values":values}).to_string();
        let (encoded, _, _, _) = fixture(raw.as_bytes());
        let packed = Packed::parse(encoded.as_bytes()).unwrap();
        let rounds = 2000;
        let mut legacy = Vec::new();
        let mut contiguous = Vec::new();
        for sample in 0..6 {
            for old in [sample % 2 == 0, sample % 2 != 0] {
                let started = Instant::now();
                for _ in 0..rounds {
                    let ok = if old {
                        let mut message = Vec::with_capacity(DOMAIN.len() + packed.payload_end);
                        message.extend_from_slice(DOMAIN);
                        message.extend_from_slice(&packed.bytes()[..packed.payload_end]);
                        hmac::verify(
                            &hmac::Key::new(hmac::HMAC_SHA256, &KEY),
                            black_box(&message),
                            &packed.bytes()[packed.payload_end..],
                        )
                        .is_ok()
                    } else {
                        black_box(&packed).authenticated(black_box(&KEY))
                    };
                    assert!(black_box(ok));
                }
                let elapsed = started.elapsed().as_micros();
                if old {
                    legacy.push(elapsed);
                } else {
                    contiguous.push(elapsed);
                }
            }
        }
        legacy.sort_unstable();
        contiguous.sort_unstable();
        println!("authentication only: rows={rounds}, payload_bytes={}, legacy_median_us={}, contiguous_median_us={}, eliminated_copy_bytes={}",
            packed.payload_end, legacy[3], contiguous[3], rounds * packed.payload_end);
    }

    #[test]
    fn contiguous_authentication_matches_legacy_domain_message() {
        // Exercise base64 padding and different content lengths. The on-disk
        // representation must stay byte-for-byte compatible with existing APKs.
        for length in [0, 1, 2, 3, 31, 32, 255, 4096, 65536] {
            let raw =
                serde_json::json!({"schemaVersion":15,"text":"甲😀x".repeat(length)}).to_string();
            let (encoded, _, _, _) = fixture(raw.as_bytes());
            let packed = Packed::parse(encoded.as_bytes()).unwrap();
            let legacy_bytes = STANDARD
                .decode(encoded.as_bytes().strip_prefix(MARKER).unwrap())
                .unwrap();
            assert_eq!(packed.bytes(), legacy_bytes);
            let mut legacy_message = DOMAIN.to_vec();
            legacy_message.extend_from_slice(&legacy_bytes[..legacy_bytes.len() - TAG_LEN]);
            assert_eq!(
                &packed.authenticated_bytes[..DOMAIN.len() + packed.payload_end],
                legacy_message,
            );
            assert!(packed.authenticated(&KEY));
            assert!(!packed.authenticated(&[8; 32]));
            let mut changed_domain = packed;
            changed_domain.authenticated_bytes[0] ^= 1;
            assert!(!changed_domain.authenticated(&KEY));
        }
    }

    #[test]
    fn packed_history_roundtrips_unicode_and_recovers_when_key_is_lost() {
        let raw = serde_json::json!({"schemaVersion":15,"notes":[{"content":"你好😀\u{0000}".repeat(4096)}]}).to_string();
        let (packed, prefix, expected, envelope) = fixture(raw.as_bytes());
        assert!(is_packed(packed.as_bytes()));
        assert!(packed.len() < raw.len() / 4);
        for key in [KEY.as_slice(), [].as_slice(), [9; 32].as_slice()] {
            assert!(verify(
                packed.as_bytes(),
                &prefix,
                &expected,
                &envelope,
                15,
                key
            ));
            assert_eq!(decode(&packed, key, 15).as_deref(), Some(raw.as_str()));
        }
        assert!(seal(raw.as_bytes(), &prefix, &expected, &envelope, 15, &[]).is_none());
    }

    #[test]
    fn recovered_history_requires_every_chunk_and_the_exact_original_length() {
        for length in [
            INFLATE_CHUNK - 1,
            INFLATE_CHUNK,
            INFLATE_CHUNK + 1,
            3 * INFLATE_CHUNK,
        ] {
            let mut raw = String::from(r#"{"schemaVersion":15}"#);
            raw.extend(std::iter::repeat_n(' ', length - raw.len()));
            let (encoded_row, _, _, _) = fixture(raw.as_bytes());
            assert_eq!(decode(&encoded_row, &[], 15).as_deref(), Some(raw.as_str()));

            let packed = Packed::parse(encoded_row.as_bytes()).unwrap();
            for declared in [length - 1, length + 1] {
                let mut bytes = packed.bytes().to_vec();
                bytes[..4].copy_from_slice(&(declared as u32).to_le_bytes());
                assert!(decode(&encoded(&bytes), &[], 15).is_none());
            }
        }
    }

    #[test]
    fn changed_row_identity_or_metadata_never_uses_a_content_receipt() {
        let (packed, prefix, expected, envelope) = fixture(br#"{"schemaVersion":15}"#);
        for (old, new) in [
            ("snapshot_history", "current_snapshot"),
            ("\x001\0", "\x003\0"),
            ("owner", "other"),
            ("\x0015\0", "\x0014\0"),
            ("\x007\0", "\x008\0"),
            ("\x002\0", "\x003\0"),
            ("\x0099\0", "\x00100\0"),
        ] {
            assert!(!verify(
                packed.as_bytes(),
                &prefix.replace(old, new),
                &expected,
                &envelope,
                15,
                &KEY
            ));
        }
        assert!(!verify(
            packed.as_bytes(),
            &prefix,
            &"0".repeat(64),
            &envelope,
            15,
            &KEY
        ));
        assert!(!verify(
            packed.as_bytes(),
            &prefix,
            &expected,
            &"0".repeat(64),
            15,
            &KEY
        ));
        let raw = br#"{"schemaVersion":15}"#;
        assert!(seal(
            raw,
            &prefix.replace("snapshot_history", "current_snapshot"),
            &expected,
            &envelope,
            15,
            &KEY
        )
        .is_none());
    }

    #[test]
    fn future_schema_and_support_floor_are_preserved_for_legacy_defaults() {
        for raw in [
            b"{}".as_slice(),
            br#"{"schemaVersion":null}"#,
            br#"{"schemaVersion":15}"#,
        ] {
            let (packed, prefix, expected, envelope) = fixture(raw);
            for key in [KEY.as_slice(), [].as_slice()] {
                assert!(!verify(
                    packed.as_bytes(),
                    &prefix,
                    &expected,
                    &envelope,
                    14,
                    key
                ));
                assert!(decode(&packed, key, 14).is_none());
                assert!(verify(
                    packed.as_bytes(),
                    &prefix,
                    &expected,
                    &envelope,
                    16,
                    key
                ));
            }
        }
        for (raw, declared) in [
            (r#"{"schemaVersion":16}"#, 15),
            (r#"{"schemaVersion":15}"#, 16),
            (r#"{"schemaVersion":15,"schemaVersion":16}"#, 15),
            (r#"{"schemaVersion":9223372036854775807}"#, 15),
            ("malformed", 15),
        ] {
            let (prefix, expected, envelope) = metadata(raw.as_bytes(), declared);
            assert!(seal(raw.as_bytes(), &prefix, &expected, &envelope, 15, &KEY).is_none());
        }
    }

    #[test]
    fn bad_payloads_truncation_and_unbounded_lengths_are_rejected() {
        let (packed, prefix, expected, envelope) = fixture(br#"{"schemaVersion":15,"notes":[]}"#);
        let original = Packed::parse(packed.as_bytes()).unwrap();
        for offset in [
            0,
            4,
            8,
            12,
            14,
            16,
            HEADER_LEN,
            original.prefix_end,
            original.digest_end,
            original.envelope_end,
            original.payload_end - 1,
        ] {
            let mut bytes = original.bytes().to_vec();
            bytes[offset] ^= 1;
            let changed = encoded(&bytes);
            assert!(
                !verify(changed.as_bytes(), &prefix, &expected, &envelope, 15, &KEY),
                "offset {offset}"
            );
            assert!(decode(&changed, &[], 15).is_none(), "offset {offset}");
        }
        for remove in [1, TAG_LEN, TAG_LEN + 1] {
            assert!(decode(
                &encoded(&original.bytes()[..original.bytes().len() - remove]),
                &KEY,
                15
            )
            .is_none());
        }
        let mut bytes = original.bytes().to_vec();
        bytes[..4].copy_from_slice(&((MAX_RAW + 1) as u32).to_le_bytes());
        assert!(decode(&encoded(&bytes), &KEY, 15).is_none());
        bytes.extend_from_slice(b"trailing");
        assert!(decode(&encoded(&bytes), &KEY, 15).is_none());
    }

    #[test]
    fn tampered_authentication_tag_only_falls_back_to_full_original_validation() {
        let (packed, prefix, expected, envelope) = fixture(br#"{"schemaVersion":15}"#);
        let original = Packed::parse(packed.as_bytes()).unwrap();
        let mut bytes = original.bytes().to_vec();
        *bytes.last_mut().unwrap() ^= 1;
        let changed = encoded(&bytes);
        assert!(!Packed::parse(changed.as_bytes())
            .unwrap()
            .authenticated(&KEY));
        assert!(verify(
            changed.as_bytes(),
            &prefix,
            &expected,
            &envelope,
            15,
            &KEY
        ));
        bytes[original.envelope_end] ^= 1;
        let changed = encoded(&bytes);
        assert!(!verify(
            changed.as_bytes(),
            &prefix,
            &expected,
            &envelope,
            15,
            &KEY
        ));
    }

    #[test]
    fn compressed_trailing_stream_and_declared_zipbomb_size_fail_even_without_key() {
        let (packed, prefix, expected, envelope) = fixture(br#"{"schemaVersion":15}"#);
        let original = Packed::parse(packed.as_bytes()).unwrap();
        let mut bytes = original.bytes().to_vec();
        bytes.splice(original.payload_end..original.payload_end, [1, 2, 3]);
        let payload_len = (original.payload_end - original.envelope_end + 3) as u32;
        bytes[16..20].copy_from_slice(&payload_len.to_le_bytes());
        assert!(!verify(
            encoded(&bytes).as_bytes(),
            &prefix,
            &expected,
            &envelope,
            15,
            &[]
        ));
        let mut bytes = original.bytes().to_vec();
        bytes[..4].copy_from_slice(&1u32.to_le_bytes());
        assert!(decode(&encoded(&bytes), &[], 15).is_none());
        // A missing zlib checksum can still yield all original JSON bytes. It
        // remains an incomplete compressed stream and cannot become a receipt.
        let mut bytes = original.bytes().to_vec();
        bytes.remove(original.payload_end - 1);
        let shortened_len = (original.payload_end - original.envelope_end - 1) as u32;
        bytes[16..20].copy_from_slice(&shortened_len.to_le_bytes());
        assert!(decode(&encoded(&bytes), &[], 15).is_none());
    }

    #[test]
    fn reused_buffers_validate_only_the_requested_range() {
        let (packed, prefix, expected, envelope) = fixture(br#"{"schemaVersion":15}"#);
        let buffer = [packed.as_bytes(), b"previous larger payload"].concat();
        assert!(verify_range(
            &buffer,
            packed.len() as i32,
            &prefix,
            &expected,
            &envelope,
            15,
            &KEY
        ));
        for length in [
            -1,
            0,
            packed.len() as i32 - 1,
            buffer.len() as i32,
            buffer.len() as i32 + 1,
        ] {
            assert!(!verify_range(
                &buffer, length, &prefix, &expected, &envelope, 15, &KEY
            ));
        }
    }

    #[test]
    fn legacy_history_without_envelope_still_requires_exact_payload_digest() {
        let raw = br#"{"schemaVersion":15}"#;
        let (prefix, expected, _) = metadata(raw, 15);
        let packed = seal(raw, &prefix, &expected, "", 15, &KEY).unwrap();
        assert!(verify(packed.as_bytes(), &prefix, &expected, "", 15, &KEY));
        assert_eq!(
            decode(&packed, &[], 15).as_deref(),
            std::str::from_utf8(raw).ok()
        );
        assert!(seal(raw, &prefix, &"0".repeat(64), "", 15, &KEY).is_none());
    }
}
