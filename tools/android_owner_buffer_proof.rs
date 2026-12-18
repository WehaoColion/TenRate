//! Android 15 SurfaceFlinger dump: perfetto.protos.{LayersTraceFileProto,
//! LayersSnapshotProto, LayersProto, LayerProto, ActiveBufferProto}.
//! This checks the app-owned live window buffer, not WM's logical display size.
const MAGIC: &[u8] = b"\x09LYRTRACE";
const MAIN: [&str; 2] = [
    "com.ofairyo.gridtimer/com.ofairyo.gridtimer.MainActivity",
    "com.ofairyo.gridtimer/.MainActivity",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buffer<'a> {
    pub layer: &'a str,
    pub width: u32,
    pub height: u32,
}

pub(crate) enum Field<'a> { Number(u64), Bytes(&'a [u8]), Other }

fn number(input: &mut &[u8]) -> Result<u64, String> {
    let mut value = 0u64;
    for shift in (0..=63).step_by(7) {
        let Some((&b, rest)) = input.split_first() else { return Err("Truncated SurfaceFlinger varint".into()); };
        *input = rest;
        if shift == 63 && b > 1 { return Err("Overflowed SurfaceFlinger varint".into()); }
        value |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 { return Ok(value); }
    }
    Err("Oversized SurfaceFlinger varint".into())
}

fn take<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8], String> {
    let Some((field, tail)) = input.split_at_checked(len) else { return Err("Truncated SurfaceFlinger field".into()); };
    *input = tail;
    Ok(field)
}

pub(crate) fn fields<'a>(mut input: &'a [u8], mut read: impl FnMut(u64, Field<'a>) -> Result<(), String>) -> Result<(), String> {
    while !input.is_empty() {
        let wire = number(&mut input)?;
        let tag = wire >> 3;
        if tag == 0 { return Err("Invalid SurfaceFlinger field number".into()); }
        let value = match wire & 7 {
            0 => Field::Number(number(&mut input)?),
            1 => { take(&mut input, 8)?; Field::Other }
            2 => {
                let len = usize::try_from(number(&mut input)?).map_err(|_| "Oversized SurfaceFlinger field")?;
                Field::Bytes(take(&mut input, len)?)
            }
            5 => { take(&mut input, 4)?; Field::Other }
            _ => return Err("Unexpected SurfaceFlinger wire type".into()),
        };
        read(tag, value)?;
    }
    Ok(())
}

fn owner_window(name: &str) -> bool {
    MAIN.iter().any(|main| {
        let Some(tail) = name.strip_prefix(main) else { return false; };
        let tail = tail.strip_prefix("(BLAST)").or_else(|| tail.strip_prefix(" (BLAST)")).unwrap_or(tail);
        tail.is_empty() || tail.strip_prefix('#').is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
    })
}

fn visible_region(region: &[u8]) -> Result<bool, String> {
    let mut visible = false;
    fields(region, |tag, value| {
        // Android 15 Perfetto surfaceflinger_common.proto: field 1 is
        // reserved (formerly a region ID); RegionProto.rect is field 2.
        if let (2, Field::Bytes(rectangle)) = (tag, value) {
            let mut rect = [0i32; 4];
            fields(rectangle, |tag, value| {
                if let (1..=4, Field::Number(n)) = (tag, value) { rect[tag as usize - 1] = n as i32; }
                Ok(())
            })?;
            visible |= rect[2] > rect[0] && rect[3] > rect[1];
        }
        Ok(())
    })?;
    Ok(visible)
}

// Sanitized counts for an incomplete unscored run. Do not save other apps'
// layer names, IDs or buffers, or use these counts as alternate proof.
#[derive(Default)]
struct EvidenceCounts {
    layers: usize,
    main_names: usize,
    main_uid: usize,
    main_uid_region_fields: usize,
    main_uid_visible: usize,
    main_uid_buffer_fields: usize,
    uid_visible_buffer_fields: usize,
    excluded_composition_snapshots: usize,
}

fn layer<'a>(record: &'a [u8], expected_uid: u32, counts: &mut EvidenceCounts) -> Result<Option<Buffer<'a>>, String> {
    let mut name = "";
    let mut owner = None;
    let mut active = None;
    let mut visible = false;
    let mut region_present = false;
    fields(record, |tag, value| {
        match (tag, value) {
            (2, Field::Bytes(bytes)) => name = std::str::from_utf8(bytes).map_err(|_| "Bad layer name")?,
            (7, Field::Bytes(bytes)) => {
                region_present = true;
                visible = visible_region(bytes)?;
            }
            (27, Field::Bytes(bytes)) => active = Some(bytes),
            (53, Field::Number(uid)) => owner = u32::try_from(uid).ok(),
            _ => {}
        }
        Ok(())
    })?;
    let exact_name = owner_window(name);
    let exact_uid = owner == Some(expected_uid);
    counts.layers += 1;
    counts.main_names += usize::from(exact_name);
    if exact_uid && exact_name {
        counts.main_uid += 1;
        counts.main_uid_region_fields += usize::from(region_present);
        counts.main_uid_visible += usize::from(visible);
        counts.main_uid_buffer_fields += usize::from(active.is_some());
    }
    counts.uid_visible_buffer_fields += usize::from(exact_uid && visible && active.is_some());
    let Some(active) = active else { return Ok(None); };
    if !visible || !exact_uid || !exact_name { return Ok(None); }
    let (mut width, mut height) = (0, 0);
    fields(active, |tag, value| {
        if let Field::Number(n) = value {
            match tag {
                1 => width = u32::try_from(n).unwrap_or(0),
                2 => height = u32::try_from(n).unwrap_or(0),
                _ => {}
            }
        }
        Ok(())
    })?;
    if width == 0 || height == 0 { return Err("Owner window has no positive active buffer".into()); }
    Ok(Some(Buffer { layer: name, width, height }))
}

pub fn active_window(bytes: &[u8], owner_uid: u32) -> Result<Buffer<'_>, String> {
    let mut entries = 0;
    let mut matches = Vec::new();
    let mut counts = EvidenceCounts::default();
    let rest = bytes.strip_prefix(MAGIC).ok_or("SurfaceFlinger dump is not a LayersTraceFileProto")?;
    fields(rest, |tag, value| {
        if let (2, Field::Bytes(entry)) = (tag, value) {
            entries += 1;
            let mut excludes_composition = false;
            fields(entry, |tag, value| {
                match (tag, value) {
                    (3, Field::Bytes(layers)) => fields(layers, |tag, value| {
                        if let (1, Field::Bytes(l)) = (tag, value) {
                            if let Some(candidate) = layer(l, owner_uid, &mut counts)? { matches.push(candidate); }
                        }
                        Ok(())
                    })?,
                    (5, Field::Number(n)) => excludes_composition = n != 0,
                    _ => {}
                }
                Ok(())
            })?;
            counts.excluded_composition_snapshots += usize::from(excludes_composition);
        }
        Ok(())
    })?;
    if entries != 1 || matches.len() != 1 {
        return Err(format!(concat!(
            "Need one visible, app-owned MainActivity active buffer; got {entries} snapshots and {} matching owner layers; ",
            "layers={} exact_main_names={} main_uid={} main_uid_region_fields={} main_uid_visible={} ",
            "main_uid_buffer_fields={} uid_visible_buffer_fields={} excluded_composition_snapshots={}"),
            matches.len(), counts.layers, counts.main_names, counts.main_uid, counts.main_uid_region_fields,
            counts.main_uid_visible, counts.main_uid_buffer_fields, counts.uid_visible_buffer_fields,
            counts.excluded_composition_snapshots, entries = entries));
    }
    Ok(matches.remove(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn varint(mut n: u64) -> Vec<u8> {
        let mut b = Vec::new();
        while n >= 0x80 { b.push(n as u8 | 0x80); n >>= 7; }
        b.push(n as u8);
        b
    }
    fn raw(tag: u64, mut bytes: Vec<u8>) -> Vec<u8> {
        let mut b = varint((tag << 3) | 2);
        b.extend(varint(bytes.len() as u64)); b.append(&mut bytes); b
    }
    fn int(tag: u64, value: u64) -> Vec<u8> {
        let mut b = varint(tag << 3); b.extend(varint(value)); b
    }
    fn trace(layers: &[(&str, u64, bool)]) -> Vec<u8> {
        let mut all = Vec::new();
        for (name, uid, visible) in layers {
            let mut l = raw(2, name.as_bytes().to_vec());
            if *visible { l.extend(raw(7, raw(2, [int(3, 1080), int(4, 2400)].concat()))); }
            l.extend(raw(27, [int(1, 1080), int(2, 2400)].concat()));
            l.extend(int(53, *uid));
            all.extend(raw(1, l));
        }
        [MAGIC.to_vec(), raw(2, raw(3, all))].concat()
    }
    // Independent literal protobuf from the Android 15 r1 AOSP schema's wire
    // fields, not the test trace builder or any decoder constants. Its active
    // buffer is 1080 x 2400; the display-space visible rect is not the buffer.
    fn api35_platform_schema_fixture() -> Vec<u8> {
        concat!(
            "09 4c 59 52 54 52 41 43 45 12 49 1a 47 0a 45 08 2a 12 26 ",
            "63 6f 6d 2e 6f 66 61 69 72 79 6f 2e 67 72 69 64 74 69 6d 65 72 2f 2e ",
            "4d 61 69 6e 41 63 74 69 76 69 74 79 23 34 32 3a 0c 12 0a 08 10 10 20 ",
            "18 90 08 20 90 12 da 01 06 08 b8 08 10 e0 12 a8 03 8b 4f"
        ).split_ascii_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
    }

    #[test]
    fn api35_schema_selects_only_field_two_rectangles_for_visibility() {
        let capture = api35_platform_schema_fixture();
        assert_eq!(active_window(&capture, 10123).unwrap(), Buffer {
            layer: "com.ofairyo.gridtimer/.MainActivity#42", width: 1080, height: 2400
        });
        assert!(active_window(&capture, 10124).unwrap_err().contains("main_uid=0"));
        assert!(active_window(&capture[..capture.len() - 1], 10123).unwrap_err().contains("Truncated"));
        let mut old_tag = capture.clone();
        let rect = old_tag.windows(4).position(|w| w == [0x3a, 0x0c, 0x12, 0x0a]).unwrap();
        old_tag[rect + 2] = 0x0a; // Old fixture, not a valid API 35 rectangle field.
        let error = active_window(&old_tag, 10123).unwrap_err();
        assert!(error.contains("0 matching owner layers"));
        assert!(error.contains("main_uid_region_fields=1 main_uid_visible=0 main_uid_buffer_fields=1"));
        assert!(!error.contains("com.ofairyo.gridtimer"));
    }

    #[test]
    fn more_than_one_owner_layer_or_snapshot_does_not_pass() {
        let both = trace(&[("com.ofairyo.gridtimer/.MainActivity#7", 10123, true),
            ("com.ofairyo.gridtimer/.MainActivity(BLAST)#8", 10123, true)]);
        let error = active_window(&both, 10123).unwrap_err();
        assert!(error.contains("1 snapshots and 2 matching owner layers"));
        let capture = api35_platform_schema_fixture();
        let doubled = [capture.as_slice(), &capture[9..]].concat();
        assert!(active_window(&doubled, 10123).unwrap_err().contains("2 snapshots and 2 matching owner layers"));
    }

    #[test]
    fn missing_real_buffer_cannot_be_replaced_by_visible_geometry() {
        let mut capture = api35_platform_schema_fixture();
        let active = capture.windows(3).position(|w| w == [0xda, 0x01, 0x06]).unwrap();
        // Omit the actual buffer field and adjust its three enclosing lengths.
        capture.drain(active..active + 9);
        for length in [10, 12, 14] { capture[length] -= 9; }
        let error = active_window(&capture, 10123).unwrap_err();
        assert!(error.contains("main_uid_visible=1 main_uid_buffer_fields=0"));
    }

    #[test]
    fn only_active_named_owner_buffer_is_evidence() {
        let name = format!("{}#42", MAIN[0]);
        let child = format!("SurfaceView[{}](BLAST)#33", MAIN[0]);
        let bytes = trace(&[(&name, 10042, true), (&child, 10042, true), (&name, 10001, true),
            (&name, 10042, false)]);
        assert_eq!(active_window(&bytes, 10042).unwrap(), Buffer { layer: &name, width: 1080, height: 2400 });
        assert!(active_window(&bytes, 10099).is_err());
        assert!(active_window(&bytes[..bytes.len()-1], 10042).is_err());
        assert!(active_window(&trace(&[(&name, 10042, true), (&name, 10042, true)]), 10042).is_err());
        assert!(active_window(b"Physical size: 1080x2400", 10042).is_err());
    }
}
