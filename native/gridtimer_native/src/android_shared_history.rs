// 3.0.3.151 - 在批次外决定温控等待时间。
// 3.0.3.150 - 相同历史片段与目录共享存储，逐条校验原始字节。
//! Independent reads: snapshot -> sequence of spans -> compressed parts.
//! A span is a short ordered list of content keys, never another version.
//! No delta chain, workspace-wide dictionary, unverified cache or global key.
use crate::{android_snapshot_codec as codec, android_snapshot_verifier as verifier};
use flate2::{write::ZlibEncoder, Compression, Decompress, FlushDecompress, Status};
use jni::{
    objects::{JByteArray, JClass, JObjectArray, JString, ReleaseMode},
    sys::{jbyteArray, jobjectArray},
    JNIEnv,
};
use ring::digest::{digest, SHA256};
use std::io::Write;

const MIN_FRAME: usize = 128 * 1024;
const MAX_FRAME: usize = 32 * 1024 * 1024;
const PART_MIN: usize = 4096;
const PART_MAX: usize = 32768;
const MAX_PARTS: usize = MAX_FRAME.div_ceil(PART_MIN);
const SPAN_MIN: usize = 12;
const SPAN_MAX: usize = 48;
const PART_MASK: u64 = 8191;

const fn table() -> [u64; 256] {
    let mut values = [0; 256];
    let mut state = 0x4368_756e_6b73_7631u64;
    let mut i = 0;
    while i < 256 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        values[i] = state;
        i += 1;
    }
    values
}
const GEAR: [u64; 256] = table();

fn part_length(data: &[u8]) -> usize {
    let end = data.len().min(PART_MAX);
    if end <= PART_MIN { return end; }
    let mut hash: u64 = 0;
    // The mask observes at most the last 13 bytes. Do not scan the
    // guaranteed prefix before the first possible split point.
    for (offset, &b) in data[..end].iter().enumerate().skip(PART_MIN - 13) {
        hash = hash.wrapping_shl(1).wrapping_add(GEAR[b as usize]);
        if offset + 1 >= PART_MIN && hash & PART_MASK == 0 { return offset + 1; }
    }
    end
}

/// Little-endian raw size, span count, then (span digest, part count,
/// [part size, part digest]...). Span keys include the exact ordered sizes.
/// A small insertion changes the local part and span without shifting all
/// following boundaries. Keys are always looked up inside one workspace.
fn plan(raw: &[u8]) -> Option<Vec<u8>> {
    if !(MIN_FRAME..=MAX_FRAME).contains(&raw.len()) { return None; }
    let mut out = Vec::new();
    out.try_reserve_exact(8 + raw.len().div_ceil(PART_MIN) * 68).ok()?;
    out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    let mut remaining = raw;
    let mut spans = 0u32;
    while !remaining.is_empty() {
        let header = out.len();
        out.resize(header + 34, 0);
        let mut count = 0u16;
        while !remaining.is_empty() && usize::from(count) < SPAN_MAX {
            let size = part_length(remaining);
            let (bytes, rest) = remaining.split_at(size);
            remaining = rest;
            let id = digest(&SHA256, bytes);
            out.extend_from_slice(&(size as u16).to_le_bytes());
            out.extend_from_slice(id.as_ref());
            count += 1;
            if usize::from(count) >= SPAN_MIN && id.as_ref()[0] & 15 == 0 { break; }
        }
        let id = digest(&SHA256, &out[header + 34..]);
        out[header..header + 32].copy_from_slice(id.as_ref());
        out[header + 32..header + 34].copy_from_slice(&count.to_le_bytes());
        spans += 1;
    }
    out[4..8].copy_from_slice(&spans.to_le_bytes());
    Some(out)
}

fn encode_part(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.is_empty() || bytes.len() > PART_MAX { return None; }
    let mut header = vec![1u8];
    header.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
    let mut stream = ZlibEncoder::new(header, Compression::fast());
    stream.write_all(bytes).ok()?;
    let mut frame = stream.finish().ok()?;
    if frame.len() >= bytes.len() + 3 {
        frame.truncate(3);
        frame[0] = 0;
        frame.extend_from_slice(bytes);
    }
    Some(frame)
}

struct Reader {
    output: Vec<u8>,
    decoder: Decompress,
}
impl Reader {
    fn new() -> Self { Self { output: Vec::new(), decoder: Decompress::new(true) } }

    fn part(&mut self, frame: &[u8], last: bool) -> Option<()> {
        let size = usize::from(u16::from_le_bytes(frame.get(1..3)?.try_into().ok()?));
        let data = frame.get(3..)?;
        let start = self.output.len();
        let end = start.checked_add(size)?;
        if size == 0 || size > PART_MAX || (!last && size < PART_MIN)
            || data.is_empty() || data.len() > size || end > MAX_FRAME
        { return None; }
        if self.output.capacity() < end + 1 {
            let target = (end + 1).max(self.output.capacity() * 2).min(MAX_FRAME + 1);
            self.output.try_reserve_exact(target - start).ok()?;
        }
        match frame[0] {
            0 if data.len() == size => self.output.extend_from_slice(data),
            1 => {
                self.decoder.reset(true);
                self.output.resize(end + 1, 0);
                let state = self.decoder.decompress(data, &mut self.output[start..], FlushDecompress::Finish).ok()?;
                if state != Status::StreamEnd || self.decoder.total_in() != data.len() as u64
                    || self.decoder.total_out() != size as u64 { return None; }
                self.output.truncate(end);
            }
            _ => return None,
        }
        Some(())
    }

    fn finish(self, prefix: &str, expected: &str, envelope: &str, supported: i32) -> Option<Vec<u8>> {
        if self.output.len() < MIN_FRAME || envelope.len() != 64
            || verifier::snapshot_table(prefix, supported) != Some("snapshot_history")
            || !verifier::verify_snapshot(&self.output, prefix, expected, envelope, supported)
        { return None; }
        Some(self.output)
    }
}

fn proof(env: &mut JNIEnv, prefix: &JString, expected: &JString, envelope: &JString, supported: i32)
    -> Option<(String, String, String)> {
    let p = env.get_string(prefix).map(String::from).ok()?;
    let d = env.get_string(expected).map(String::from).ok()?;
    let e = env.get_string(envelope).map(String::from).ok()?;
    if p.len() > 16384 || e.len() != 64 || d.len() != 64
        || verifier::snapshot_table(&p, supported) != Some("snapshot_history")
    { return None; }
    Some((p, d, e))
}

// The caller passes the immutable bytes from its pinned transaction. The
// original remains the authority until the newly stored data round trips.
#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativePrepareBlocks(
    mut env: JNIEnv, _class: JClass, stored: JByteArray, prefix: JString, expected: JString,
    envelope: JString, supported: i32, limit: i32,
) -> jobjectArray {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (p, d, e) = proof(&mut env, &prefix, &expected, &envelope, supported)?;
        let cap = usize::try_from(limit).ok()?.min(MAX_FRAME);
        let len = usize::try_from(env.get_array_length(&stored).ok()?).ok()?;
        if len == 0 || len > MAX_FRAME || cap < MIN_FRAME { return None; }
        let (decoded, layout) = {
            // SAFETY: no writer has the array during the synchronous call.
            let elements = unsafe { env.get_array_elements(&stored, ReleaseMode::NoCopyBack) }.ok()?;
            let source = unsafe { std::slice::from_raw_parts(elements.as_ptr().cast::<u8>(), len) };
            if codec::is_packed(source) {
                let raw = codec::decode_for_sharing(source, &p, &d, &e, supported, cap)?;
                let layout = plan(&raw)?;
                (Some(raw), layout)
            } else {
                if len > cap || !verifier::verify_snapshot(source, &p, &d, &e, supported) { return None; }
                (None, plan(source)?)
            }
        };
        let bytes = if let Some(raw) = decoded { env.byte_array_from_slice(&raw).ok()? } else { stored };
        let layout = env.byte_array_from_slice(&layout).ok()?;
        let result = env.new_object_array(2, "[B", &bytes).ok()?;
        env.set_object_array_element(&result, 1, layout).ok()?;
        Some(result.into_raw())
    })).ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativePackPart(
    mut env: JNIEnv, _class: JClass, raw: JByteArray,
) -> jbyteArray {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let n = usize::try_from(env.get_array_length(&raw).ok()?).ok()?;
        if !(1..=PART_MAX).contains(&n) { return None; }
        let bytes = env.convert_byte_array(&raw).ok()?;
        let frame = encode_part(&bytes)?;
        env.byte_array_from_slice(&frame).ok().map(|a| a.into_raw())
    })).ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativeRestoreBlocks(
    mut env: JNIEnv, _class: JClass, parts: JObjectArray, prefix: JString, expected: JString,
    envelope: JString, supported: i32,
) -> jbyteArray {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (p, d, e) = proof(&mut env, &prefix, &expected, &envelope, supported)?;
        let n = usize::try_from(env.get_array_length(&parts).ok()?).ok()?;
        if !(1..=MAX_PARTS).contains(&n) { return None; }
        let mut reader = Reader::new();
        for i in 0..n {
            let frame = env.get_object_array_element(&parts, i as i32).ok()?;
            if frame.is_null() { return None; }
            let frame = env.auto_local(JByteArray::from(frame));
            let length = usize::try_from(env.get_array_length(&*frame).ok()?).ok()?;
            if !(4..=PART_MAX + 3).contains(&length) { return None; }
            let bytes = env.convert_byte_array(&*frame).ok()?;
            reader.part(&bytes, i + 1 == n)?;
        }
        let raw = reader.finish(&p, &d, &e, supported)?;
        env.byte_array_from_slice(&raw).ok().map(|a| a.into_raw())
    })).ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativeStorageDelay(
    _env: JNIEnv, _class: JClass, status: i32, previous_ms: i64, cooling_ms: i64,
) -> i64 {
    crate::android_storage_pacing::delay_ms(status, previous_ms, cooling_ms)
}

#[cfg(test)]
#[path = "android_shared_history_tests.rs"]
mod tests;
