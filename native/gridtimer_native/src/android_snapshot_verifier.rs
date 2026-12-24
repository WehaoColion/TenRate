// Retain legacy payload copies only when this worker observes actual repetition.
// v3.0.2.106 - Reuse authenticated legacy payload digests only after exact bounded byte equality.
// v3.0.2.87 - Reject malformed nonlegacy envelopes before reading large snapshot payloads.
// v3.0.2.67 - Reject impossible payload digest metadata before hashing any snapshot bytes.
// v3.0.2.15 - Reuse validated JSON schema headers by independently computed payload digest.
// v3.0.2.10 - Parse plain and packed snapshot row metadata with the same rules.
use jni::objects::{JByteArray, JClass, JString, ReleaseMode};
use jni::sys::{jboolean, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;
use ring::digest::{Context, SHA256};
use serde::Deserialize;

#[derive(Deserialize)]
struct SchemaHeader {
    #[serde(rename = "schemaVersion")]
    version: Option<i64>,
}

fn hex_matches(digest: &[u8], expected: &str) -> bool {
    if expected.len() != digest.len() * 2 {
        return false;
    }
    const HEX: &[u8; 16] = b"0123456789abcdef";
    digest
        .iter()
        .zip(expected.as_bytes().chunks_exact(2))
        .all(|(byte, pair)| {
            pair[0].to_ascii_lowercase() == HEX[(byte >> 4) as usize]
                && pair[1].to_ascii_lowercase() == HEX[(byte & 15) as usize]
        })
}

pub(super) fn snapshot_table(prefix: &str, supported: i32) -> Option<&str> {
    // Domain, table, row ID, owner, schema, revision, count, timestamp, final NUL.
    let mut fields = prefix.splitn(9, '\0');
    if fields.next()? != "gridtimer-snapshot-envelope-v1" {
        return None;
    }
    let table = fields.next()?;
    if !matches!(table, "current_snapshot" | "snapshot_history") {
        return None;
    }
    let schema = fields.nth(2)?.parse::<i64>().ok()?;
    let terminator = fields.nth(3)?;
    (terminator.is_empty() && schema <= i64::from(supported)).then_some(table)
}

/// Android owns the only SQLite connection/transaction used for this read. The
/// prefix is the original envelope's small metadata part, including its final NUL.
/// Every payload and its envelope are verified, and the entire JSON is scanned for
/// the top-level version without materializing note/session objects.
pub fn verify_snapshot(
    raw: &[u8],
    prefix: &str,
    expected: &str,
    envelope: &str,
    supported: i32,
) -> bool {
    check_snapshot(raw, prefix, expected, envelope, supported).is_some()
}

/// Bound to this exact immutable payload. Only the full verifier can issue it.
pub(super) struct VerifiedSnapshot<'a> {
    raw: &'a [u8],
    digest: [u8; 32],
}

impl<'a> VerifiedSnapshot<'a> {
    pub(super) fn into_parts(self) -> (&'a [u8], [u8; 32]) {
        (self.raw, self.digest)
    }
}

pub(super) fn check_snapshot<'a>(
    raw: &'a [u8],
    prefix: &str,
    expected: &str,
    envelope: &str,
    supported: i32,
) -> Option<VerifiedSnapshot<'a>> {
    let Some(table) = snapshot_table(prefix, supported) else {
        return None;
    };
    // The SQL guard treats a missing digest as a known failed proof, not
    // permission to accept a row. Reject malformed metadata before scanning raw.
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    // Reject malformed nonlegacy envelope metadata before hashing a large
    // payload. Empty legacy history envelopes retain their existing semantics.
    let legacy_history = envelope.is_empty() && table == "snapshot_history";
    if !legacy_history && (envelope.len() != 64 || !envelope.bytes().all(|b| b.is_ascii_hexdigit())) {
        return None;
    }
    // A cached digest is proof only for the exact previously authenticated bytes.
    // Never trust the row's declared digest as a cache key. Sealed rows always
    // perform their independent payload and envelope hashes.
    let reused = if legacy_history { cached_legacy_digest(raw) } else { None };
    let key: [u8; 32] = reused.unwrap_or_else(|| {
        ring::digest::digest(&SHA256, raw).as_ref().try_into().expect("SHA256 length")
    });
    if !hex_matches(&key, expected) {
        return None;
    }
    // Old history rows predate envelope seals. They are never selected as current
    // by this fast path: verify their payload and BOTH schema barriers, but do not
    // use their unsealed revision/item count as authority. An unsealed current or
    // a present-but-invalid envelope must still use the original recovery path.
    if !legacy_history {
        let mut digest = Context::new(&SHA256);
        digest.update(prefix.as_bytes());
        digest.update(raw);
        if !hex_matches(digest.finish().as_ref(), envelope) {
            return None;
        }
    }
    // Every row still proves its actual bytes, its applicable envelope and
    // declared schema. The independently proved digest keys the JSON header.
    let accepted = VERIFIED_JSON_HEADER.with(|cached| {
        if let Some((previous, version)) = cached.get() {
            if previous == key {
                return version.unwrap_or(i64::from(supported)) <= i64::from(supported);
            }
        }
        let Ok(header) = serde_json::from_slice::<SchemaHeader>(raw) else {
            return false;
        };
        cached.set(Some((key, header.version)));
        header.version.unwrap_or(i64::from(supported)) <= i64::from(supported)
    });
    if accepted && legacy_history && raw.len() <= MAX_LEGACY_CACHE_BYTES {
        LEGACY_PAYLOAD_PROOF.with(|slot| {
            let mut proof = slot.borrow_mut();
            if reused.is_some() {
                proof.repeated = true;
            } else {
                proof.observe_verified(raw, key);
            }
        });
    }
    accepted.then_some(VerifiedSnapshot { raw, digest: key })
}

// Bounded per verifier worker, discarded on worker exit. This is only an
// in-process proof of byte equality, never persisted or shared across threads.
const MAX_LEGACY_CACHE_BYTES: usize = 256 * 1024;
#[derive(Default)]
struct LegacyPayloadProof {
    candidate: Option<[u8; 32]>,
    bytes: Option<Vec<u8>>,
    repeated: bool,
}

impl LegacyPayloadProof {
    fn observe_verified(&mut self, raw: &[u8], digest: [u8; 32]) {
        // A digest is only an admission hint, never a cache hit. A distinct
        // stream never copies a cache payload. After a real repeat also admit
        // one successor, so repeated pairs recover the original fast path.
        let repeated = self.candidate == Some(digest);
        self.bytes = (repeated || self.repeated).then(|| raw.to_vec());
        self.repeated = repeated;
        self.candidate = Some(digest);
    }
}

fn cached_legacy_digest(raw: &[u8]) -> Option<[u8; 32]> {
    if raw.len() > MAX_LEGACY_CACHE_BYTES { return None; }
    LEGACY_PAYLOAD_PROOF.with(|slot| {
        let proof = slot.borrow();
        if proof.bytes.as_deref() == Some(raw) { proof.candidate } else { None }
    })
}

thread_local! {
    static LEGACY_PAYLOAD_PROOF: std::cell::RefCell<LegacyPayloadProof> =
        const { std::cell::RefCell::new(LegacyPayloadProof { candidate: None, bytes: None, repeated: false }) };
    static VERIFIED_JSON_HEADER: std::cell::Cell<Option<([u8; 32], Option<i64>)>> =
        const { std::cell::Cell::new(None) };
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_data_NativeSnapshotVerifier_nativeVerify(
    mut env: JNIEnv,
    _class: JClass,
    payload: JByteArray,
    length: i32,
    prefix: JString,
    expected: JString,
    envelope: JString,
    supported: i32,
) -> jboolean {
    let Ok(prefix) = env.get_string(&prefix).map(String::from) else {
        return JNI_FALSE;
    };
    let Ok(expected) = env.get_string(&expected).map(String::from) else {
        return JNI_FALSE;
    };
    let Ok(envelope) = env.get_string(&envelope).map(String::from) else {
        return JNI_FALSE;
    };
    // SAFETY: the caller exclusively owns this buffer until verification returns.
    // Its pool cannot recycle it while borrowed. The RAII guard releases/pins or
    // discards the VM copy before the buffer becomes reusable.
    let Ok(bytes) = (unsafe { env.get_array_elements(&payload, ReleaseMode::NoCopyBack) }) else {
        return JNI_FALSE;
    };
    let raw = unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast::<u8>(), bytes.len()) };
    if std::panic::catch_unwind(|| {
        verify_snapshot_range(raw, length, &prefix, &expected, &envelope, supported)
    })
    .unwrap_or(false)
    {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

fn verify_snapshot_range(
    buffer: &[u8],
    length: i32,
    prefix: &str,
    expected: &str,
    envelope: &str,
    supported: i32,
) -> bool {
    let Ok(length) = usize::try_from(length) else {
        return false;
    };
    buffer
        .get(..length)
        .is_some_and(|raw| verify_snapshot(raw, prefix, expected, envelope, supported))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    fn seal(raw: &[u8], schema: i64) -> (String, String, String) {
        let prefix = format!(
            "gridtimer-snapshot-envelope-v1\0snapshot_history\x001\0a\0{schema}\x007\x002\x0099\0"
        );
        // Independent representation of the existing Android envelope protocol.
        let canonical = [prefix.as_bytes(), raw].concat();
        (
            prefix,
            hex(ring::digest::digest(&SHA256, raw).as_ref()),
            hex(ring::digest::digest(&SHA256, &canonical).as_ref()),
        )
    }

    #[test]
    fn reused_buffer_checks_exact_length_and_rejects_partial_or_invalid_ranges() {
        let raw = br#"{"schemaVersion":15,"notes":[]}"#;
        let (prefix, digest, envelope) = seal(raw, 15);
        let buffer = [raw.as_slice(), b"stale bytes from a longer snapshot"].concat();
        assert!(verify_snapshot_range(
            &buffer,
            raw.len() as i32,
            &prefix,
            &digest,
            &envelope,
            15
        ));
        for length in [
            -1,
            0,
            raw.len() as i32 - 1,
            buffer.len() as i32,
            buffer.len() as i32 + 1,
        ] {
            assert!(!verify_snapshot_range(
                &buffer, length, &prefix, &digest, &envelope, 15
            ));
        }
    }

    #[test]
    fn large_unicode_snapshot_keeps_exact_payload_and_envelope_protocol() {
        let raw = serde_json::json!({"notes":[{"content":"你好😀\u{0000}\\\"".repeat(20_000),"schemaVersion":999}],"schemaVersion":15}).to_string();
        let (prefix, digest, envelope) = seal(raw.as_bytes(), 15);
        assert!(verify_snapshot(
            raw.as_bytes(),
            &prefix,
            &digest,
            &envelope,
            15
        ));
        assert!(verify_snapshot(
            raw.as_bytes(),
            &prefix,
            &digest.to_uppercase(),
            &envelope.to_uppercase(),
            15
        ));
        let mut corrupt = raw.into_bytes();
        corrupt[40] ^= 1;
        assert!(!verify_snapshot(&corrupt, &prefix, &digest, &envelope, 15));
    }

    #[test]
    fn changed_payload_metadata_or_unsealed_envelope_rejects_the_receipt() {
        let raw = br#"{"schemaVersion":15,"notes":[]}"#;
        let (prefix, digest, envelope) = seal(raw, 15);
        for (from, to) in [
            ("snapshot_history", "current_snapshot"),
            ("\x001\0", "\x003\0"),
            ("\0a\0", "\0b\0"),
            ("\x0015\0", "\x0014\0"),
            ("\x007\0", "\x008\0"),
            ("\x002\0", "\x003\0"),
            ("\x0099\0", "\x00100\0"),
        ] {
            let changed = prefix.replace(from, to);
            assert_ne!(prefix, changed);
            assert!(!verify_snapshot(raw, &changed, &digest, &envelope, 15));
        }
        for invalid in ["", "bad", &"z".repeat(64)] {
            assert!(!verify_snapshot(raw, &prefix, invalid, &envelope, 15));
        }
        assert!(!verify_snapshot(raw, &prefix, &digest, "bad", 15));
    }

    #[test]
    fn legacy_history_checks_payload_and_both_versions_but_cannot_seal_current() {
        let raw = br#"{"schemaVersion":15}"#;
        let (prefix, digest, _) = seal(raw, 15);
        assert!(verify_snapshot(raw, &prefix, &digest, "", 15));
        assert!(!verify_snapshot(raw, &prefix, "bad", "", 15));
        assert!(!verify_snapshot(
            raw,
            &prefix.replace("snapshot_history", "current_snapshot"),
            &digest,
            "",
            15
        ));
        let (future_column, digest, _) = seal(raw, 16);
        assert!(!verify_snapshot(raw, &future_column, &digest, "", 15));
        let future = br#"{"schemaVersion":16}"#;
        let (prefix, digest, _) = seal(future, 15);
        assert!(!verify_snapshot(future, &prefix, &digest, "", 15));
    }

    #[test]
    fn legacy_exact_byte_proof_rejects_same_length_corruption_and_wrong_metadata() {
        LEGACY_PAYLOAD_PROOF.with(|slot| *slot.borrow_mut() = LegacyPayloadProof::default());
        let raw = br#"{"schemaVersion":15,"notes":[1]}"#;
        let (prefix, digest, envelope) = seal(raw, 15);
        assert!(cached_legacy_digest(raw).is_none());
        assert!(verify_snapshot(raw, &prefix, &digest, "", 15));
        assert!(cached_legacy_digest(raw).is_none(), "one proof never admits a payload");
        assert!(verify_snapshot(raw, &prefix, &digest, "", 15));
        assert!(cached_legacy_digest(raw).is_some());
        let corrupt = br#"{"schemaVersion":15,"notes":[2]}"#;
        assert_eq!(raw.len(), corrupt.len());
        assert!(cached_legacy_digest(corrupt).is_none());
        assert!(!verify_snapshot(corrupt, &prefix, &digest, "", 15));
        assert!(!verify_snapshot(raw, &prefix, &"0".repeat(64), "", 15));
        assert!(!verify_snapshot(raw, &prefix, &digest, "", 14));
        assert!(!verify_snapshot(raw, &prefix.replace("snapshot_history", "current_snapshot"), &digest, "", 15));
        assert!(!verify_snapshot(raw, &prefix.replace("\0a\0", "\0b\0"), &digest, &envelope, 15));
        assert!(cached_legacy_digest(&vec![0; MAX_LEGACY_CACHE_BYTES + 1]).is_none());
    }

    #[test]
    fn distinct_legacy_rows_stay_uncopied_and_rejected_rows_cannot_prime_the_cache() {
        LEGACY_PAYLOAD_PROOF.with(|slot| *slot.borrow_mut() = LegacyPayloadProof::default());
        let mut raw = br#"{"schemaVersion":15}"#.to_vec();
        raw.resize(24_312, b' ');
        for ordinal in 0..513_u16 {
            for (bit, byte) in raw.iter_mut().rev().take(10).enumerate() {
                *byte = if ordinal & (1 << bit) == 0 { b' ' } else { b'\t' };
            }
            let (prefix, digest, _) = seal(&raw, 15);
            assert!(verify_snapshot(&raw, &prefix, &digest, "", 15));
            LEGACY_PAYLOAD_PROOF.with(|slot| assert!(slot.borrow().bytes.is_none()));
        }
        let last = raw.len() - 20;
        raw[last] = b'\t';
        let (prefix, digest, _) = seal(&raw, 15);
        assert!(!verify_snapshot(&raw, &prefix, &"0".repeat(64), "", 15));
        assert!(verify_snapshot(&raw, &prefix, &digest, "", 15));
        assert!(cached_legacy_digest(&raw).is_none());
        assert!(verify_snapshot(&raw, &prefix, &digest, "", 15));
        assert!(cached_legacy_digest(&raw).is_some());
        raw[last + 1] = b'\t';
        assert!(cached_legacy_digest(&raw).is_none(), "equal lengths are not equal bytes");
        assert!(!verify_snapshot(&raw, &prefix, &digest, "", 15));
        let (_, next, _) = seal(&raw, 15);
        assert!(verify_snapshot(&raw, &prefix, &next, "", 15));
        assert!(cached_legacy_digest(&raw).is_some(), "a repeat primes one successor");
        raw[last + 2] = b'\t';
        let (_, next, _) = seal(&raw, 15);
        assert!(verify_snapshot(&raw, &prefix, &next, "", 15));
        LEGACY_PAYLOAD_PROOF.with(|slot| assert!(slot.borrow().bytes.is_none()));
    }

    #[test]
    fn raw_future_schema_cannot_hide_behind_a_supported_sealed_column() {
        for (schema, raw) in [
            (15, r#"{"notes":[{"schemaVersion":15}],"schemaVersion":16}"#),
            (16, r#"{"schemaVersion":15}"#),
            // A 32-bit cursor would truncate this column to supported 15.
            (4_294_967_311, r#"{"schemaVersion":15}"#),
            (15, r#"{"schemaVersion":9223372036854775807}"#),
            (15, r#"{"schemaVersion":15,"schemaVersion":16}"#),
            (15, "malformed"),
            (15, r#"{"schemaVersion":15} trailing"#),
        ] {
            let (prefix, digest, envelope) = seal(raw.as_bytes(), schema);
            assert!(
                !verify_snapshot(raw.as_bytes(), &prefix, &digest, &envelope, 15),
                "{raw}"
            );
        }
    }

    #[test]
    fn repeated_payload_cache_never_bypasses_digest_envelope_or_schema() {
        let raw = br#"{"schemaVersion":15,"notes":[]}"#;
        let (prefix, digest, envelope) = seal(raw, 15);
        assert!(verify_snapshot(raw, &prefix, &digest, &envelope, 15));
        assert!(verify_snapshot(raw, &prefix, &digest, &envelope, 15));
        assert!(!verify_snapshot(raw, &prefix, &digest, "invalid", 15));
        assert!(!verify_snapshot(raw, &prefix, "invalid", &envelope, 15));
        assert!(!verify_snapshot(raw, &prefix, &digest, &envelope, 14));
        let changed = br#"{"schemaVersion":16,"notes":[]}"#;
        assert!(!verify_snapshot(changed, &prefix, &digest, &envelope, 15));
        let (other_prefix, other_digest, other_envelope) = seal(changed, 15);
        assert!(!verify_snapshot(changed, &other_prefix, &other_digest, &other_envelope, 15));
        assert!(verify_snapshot(raw, &prefix, &digest, &envelope, 15));
    }

    #[test]
    fn legacy_defaults_and_nested_versions_do_not_imply_future_schema() {
        for raw in [
            "{}",
            r#"{"schemaVersion":null}"#,
            r#"{"notes":[{"schemaVersion":999}],"schemaVersion":15}"#,
        ] {
            let (prefix, digest, envelope) = seal(raw.as_bytes(), 15);
            assert!(verify_snapshot(
                raw.as_bytes(),
                &prefix,
                &digest,
                &envelope,
                15
            ));
        }
    }
}
