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

enum Field<'a> { Number(u64), Bytes(&'a [u8]), Other }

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

fn fields<'a>(mut input: &'a [u8], mut read: impl FnMut(u64, Field<'a>) -> Result<(), String>) -> Result<(), String> {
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
        if let (1, Field::Bytes(rectangle)) = (tag, value) {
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

fn layer(record: &[u8], expected_uid: u32) -> Result<Option<Buffer<'_>>, String> {
    let mut name = "";
    let mut owner = None;
    let mut active = None;
    let mut visible = false;
    fields(record, |tag, value| {
        match (tag, value) {
            (2, Field::Bytes(bytes)) => name = std::str::from_utf8(bytes).map_err(|_| "Bad layer name")?,
            (7, Field::Bytes(bytes)) => visible = visible_region(bytes)?,
            (27, Field::Bytes(bytes)) => active = Some(bytes),
            (53, Field::Number(uid)) => owner = u32::try_from(uid).ok(),
            _ => {}
        }
        Ok(())
    })?;
    let Some(active) = active else { return Ok(None); };
    if !visible || owner != Some(expected_uid) || !owner_window(name) { return Ok(None); }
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
    let rest = bytes.strip_prefix(MAGIC).ok_or("SurfaceFlinger dump is not a LayersTraceFileProto")?;
    fields(rest, |tag, value| {
        if let (2, Field::Bytes(entry)) = (tag, value) {
            entries += 1;
            fields(entry, |tag, value| {
                if let (3, Field::Bytes(layers)) = (tag, value) {
                    fields(layers, |tag, value| {
                        if let (1, Field::Bytes(l)) = (tag, value) {
                            if let Some(candidate) = layer(l, owner_uid)? { matches.push(candidate); }
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        Ok(())
    })?;
    if entries != 1 || matches.len() != 1 {
        return Err(format!("Need one visible, app-owned MainActivity active buffer; got {entries} snapshots and {} matching owner layers", matches.len()));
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
            if *visible { l.extend(raw(7, raw(1, [int(3, 1080), int(4, 2400)].concat()))); }
            l.extend(raw(27, [int(1, 1080), int(2, 2400)].concat()));
            l.extend(int(53, *uid));
            all.extend(raw(1, l));
        }
        [MAGIC.to_vec(), raw(2, raw(3, all))].concat()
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
