//! Bounded, offline Word body preview and explicit text-only copy export.
//! This is NOT a layout-preserving round-trip editor.
//! Never extract ZIP entries to disk or resolve external relationships.
//! Keep the original package as the authoritative attachment.
use std::{collections::HashSet, io::{Cursor, Read, Write}};
use serde::Serialize;
use xml::reader::{EventReader, XmlEvent};

const MAX_PACKAGE: usize = 32 * 1024 * 1024;
const MAX_XML: usize = 8 * 1024 * 1024;
const MAX_EXPANDED: u64 = 128 * 1024 * 1024;
const MAX_PARTS: usize = 4096;
const MAX_REL_XML: usize = 1024 * 1024;
const MAX_REL_TOTAL: usize = 8 * 1024 * 1024;
const REL_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const MAX_DEPTH: usize = 128;
const MAX_PARAGRAPHS: usize = 100_000;
const WORD_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const STRICT_WORD_NS: &str = "http://purl.oclc.org/ooxml/wordprocessingml/main";

#[derive(Debug, PartialEq, Eq)]
pub enum WordError { Bounds, Package, UnsafePart, Xml, Unsupported }

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct WordPreview {
    pub paragraphs: Vec<String>,
    // The preview intentionally makes no layout or fidelity promise.
    pub text_only: bool,
}

pub fn preview_docx(bytes: &[u8]) -> Result<WordPreview, WordError> {
    if bytes.is_empty() || bytes.len() > MAX_PACKAGE { return Err(WordError::Bounds); }
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| WordError::Package)?;
    if archive.len() > MAX_PARTS { return Err(WordError::Bounds); }
    let mut names = HashSet::new();
    let mut total = 0u64;
    let mut document = None;
    let mut relationship_bytes = 0usize;
    for i in 0..archive.len() {
        let mut part = archive.by_index(i).map_err(|_| WordError::Package)?;
        let name = part.name().to_owned();
        let clean = name.trim_end_matches('/');
        if clean.is_empty() || clean.starts_with('/') || clean.contains('\\') || clean.contains(':')
            || clean.split('/').any(|p| p.is_empty() || p == "." || p == "..")
            || !names.insert(clean.to_ascii_lowercase()) {
            return Err(WordError::UnsafePart);
        }
        let lower = clean.to_ascii_lowercase();
        if lower.contains("vbaproject") || lower.starts_with("word/embeddings/")
            || lower.starts_with("word/activex/") { return Err(WordError::UnsafePart); }
        total = total.checked_add(part.size()).ok_or(WordError::Bounds)?;
        if total > MAX_EXPANDED { return Err(WordError::Bounds); }
        if lower.ends_with(".rels") {
            if part.size() > MAX_REL_XML as u64 { return Err(WordError::Bounds); }
            let mut raw = Vec::new();
            (&mut part).take((MAX_REL_XML + 1) as u64).read_to_end(&mut raw).map_err(|_| WordError::Package)?;
            if raw.len() > MAX_REL_XML || raw.len() as u64 != part.size() { return Err(WordError::Bounds); }
            relationship_bytes = relationship_bytes.checked_add(raw.len()).ok_or(WordError::Bounds)?;
            if relationship_bytes > MAX_REL_TOTAL { return Err(WordError::Bounds); }
            reject_external_relationships(&raw)?;
        } else if name == "word/document.xml" {
            if part.size() > MAX_XML as u64 { return Err(WordError::Bounds); }
            let mut raw = Vec::new();
            (&mut part).take((MAX_XML + 1) as u64).read_to_end(&mut raw).map_err(|_| WordError::Package)?;
            if raw.len() > MAX_XML { return Err(WordError::Bounds); }
            document = Some(raw);
        }
    }
    if !names.contains("[content_types].xml") || !names.contains("_rels/.rels") {
        return Err(WordError::Package);
    }
    let raw = document.ok_or(WordError::Package)?;
    parse_body(&raw)
}

// Reject external relationships, including linked images and attached
// templates, before handing an untrusted package to any future editor.
// Inspect all relationship parts, not merely the main document's links.
fn reject_external_relationships(raw: &[u8]) -> Result<(), WordError> {
    let source = std::str::from_utf8(raw).map_err(|_| WordError::Unsupported)?;
    if source.contains("<!DOCTYPE") || source.contains("<!ENTITY") { return Err(WordError::UnsafePart); }
    let mut depth = 0usize;
    let mut root_seen = false;
    for event in EventReader::new(source.as_bytes()) {
        match event.map_err(|_| WordError::Xml)? {
            XmlEvent::StartElement { name, attributes, .. } => {
                depth += 1;
                if name.namespace.as_deref() != Some(REL_NS) { return Err(WordError::UnsafePart); }
                match (depth, name.local_name.as_str()) {
                    (1, "Relationships") if !root_seen => root_seen = true,
                    (2, "Relationship") => {
                        let mut target = None;
                        for attr in attributes {
                            match attr.name.local_name.as_str() {
                                "TargetMode" if attr.name.namespace.is_some() || attr.value != "Internal" =>
                                    return Err(WordError::UnsafePart),
                                "Target" => {
                                    if attr.name.namespace.is_some() || target.replace(attr.value).is_some() {
                                        return Err(WordError::UnsafePart);
                                    }
                                }
                                _ => {}
                            }
                        }
                        // Missing TargetMode defaults to Internal, but a URI
                        // with an external authority or scheme is not an OPC
                        // internal part target. Never trust the mode alone.
                        if !target.as_deref().is_some_and(is_internal_relationship_target) {
                            return Err(WordError::UnsafePart);
                        }
                    }
                    _ => return Err(WordError::UnsafePart),
                }
            }
            XmlEvent::EndElement { .. } => depth = depth.checked_sub(1).ok_or(WordError::Xml)?,
            XmlEvent::Characters(value) | XmlEvent::CData(value) if !value.trim().is_empty() =>
                return Err(WordError::Xml),
            _ => {}
        }
    }
    if !root_seen || depth != 0 { return Err(WordError::Xml); }
    Ok(())
}

// Accept relative part references (including ../) and package-root
// references. Reject ambiguous separators and encoded URI delimiters;
// do not percent-decode repeatedly or resolve a target against a network URL.
fn is_internal_relationship_target(target: &str) -> bool {
    if target.is_empty() || target.trim() != target || target.starts_with("//")
        || target.contains([':', '\\']) || target.chars().any(char::is_control) {
        return false;
    }
    let bytes = target.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let Some(pair) = bytes.get(i + 1..i + 3) else { return false };
            let Ok(hex) = std::str::from_utf8(pair) else { return false };
            let Ok(value) = u8::from_str_radix(hex, 16) else { return false };
            if !pair.iter().all(u8::is_ascii_hexdigit)
                || matches!(value, b':' | b'/' | b'\\' | b'%')
                || value.is_ascii_control() {
                return false;
            }
            i += 3;
        } else {
            i += 1;
        }
    }
    true
}

fn word_name(name: &xml::name::OwnedName) -> bool {
    matches!(name.namespace.as_deref(), Some(WORD_NS | STRICT_WORD_NS))
}

fn parse_body(raw: &[u8]) -> Result<WordPreview, WordError> {
    // OOXML body parts are required to be Unicode. Reject declarations capable
    // of defining custom entities, and avoid accepting ambiguous encodings.
    let source = std::str::from_utf8(raw).map_err(|_| WordError::Unsupported)?;
    if source.contains("<!DOCTYPE") || source.contains("<!ENTITY") { return Err(WordError::UnsafePart); }
    let mut paragraphs = Vec::new();
    let mut paragraph = None::<String>;
    let mut depth = 0usize;
    let mut body_depth = None;
    let mut text_depth = None;
    let mut seen_document = false;
    let mut seen_body = false;
    for event in EventReader::new(source.as_bytes()) {
        match event.map_err(|_| WordError::Xml)? {
            XmlEvent::StartElement { name, .. } => {
                depth += 1;
                if depth > MAX_DEPTH { return Err(WordError::Bounds); }
                if depth == 1 {
                    if !word_name(&name) || name.local_name != "document" { return Err(WordError::Unsupported); }
                    seen_document = true;
                }
                if !word_name(&name) { continue; }
                match name.local_name.as_str() {
                    "body" if depth == 2 && !seen_body => { body_depth = Some(depth); seen_body = true; }
                    "p" if body_depth.is_some() => {
                        if paragraph.is_some() { return Err(WordError::Unsupported); }
                        paragraph = Some(String::new());
                    }
                    "t" if paragraph.is_some() => text_depth = Some(depth),
                    "tab" if paragraph.is_some() => paragraph.as_mut().unwrap().push('\t'),
                    "br" | "cr" if paragraph.is_some() => paragraph.as_mut().unwrap().push('\n'),
                    _ => {}
                }
            }
            XmlEvent::Characters(value) | XmlEvent::CData(value) | XmlEvent::Whitespace(value)
                if text_depth.is_some() => {
                paragraph.as_mut().ok_or(WordError::Xml)?.push_str(&value);
            }
            XmlEvent::EndElement { name } => {
                if text_depth == Some(depth) { text_depth = None; }
                if word_name(&name) && name.local_name == "p" && body_depth.is_some() {
                    if paragraphs.len() >= MAX_PARAGRAPHS { return Err(WordError::Bounds); }
                    paragraphs.push(paragraph.take().ok_or(WordError::Xml)?);
                }
                if body_depth == Some(depth) { body_depth = None; }
                depth = depth.checked_sub(1).ok_or(WordError::Xml)?;
            }
            _ => {}
        }
    }
    if !seen_document || !seen_body || depth != 0 || paragraph.is_some() { return Err(WordError::Xml); }
    Ok(WordPreview { paragraphs, text_only: true })
}

const MAX_EDIT_BYTES: usize = 512 * 1024;
const MAX_EDIT_PARAGRAPHS: usize = 4_000;

// Export a NEW package, never rewrite any part or relationship from the input.
// This intentionally represents plain text, not the original Word layout.
pub fn create_text_docx(text: &str) -> Result<Vec<u8>, WordError> {
    if text.len() > MAX_EDIT_BYTES || text.split('\n').count() > MAX_EDIT_PARAGRAPHS {
        return Err(WordError::Bounds);
    }
    if text.chars().any(|c| !matches!(c, '\t' | '\n' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}')) {
        return Err(WordError::Xml);
    }
    let mut xml = String::from(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#);
    for line in text.split('\n') {
        xml.push_str("<w:p><w:r>");
        for (index, segment) in line.split('\t').enumerate() {
            if index != 0 { xml.push_str("<w:tab/>"); }
            xml.push_str(r#"<w:t xml:space="preserve">"#);
            for ch in segment.chars() {
                match ch {
                    '&' => xml.push_str("&amp;"),
                    '<' => xml.push_str("&lt;"),
                    '>' => xml.push_str("&gt;"),
                    _ => xml.push(ch),
                }
            }
            xml.push_str("</w:t>");
            if xml.len() > MAX_XML { return Err(WordError::Bounds); }
        }
        xml.push_str("</w:r></w:p>");
    }
    xml.push_str("</w:body></w:document>");
    if xml.len() > MAX_XML { return Err(WordError::Bounds); }
    let types = r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;
    let rels = r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, body) in [("[Content_Types].xml", types), ("_rels/.rels", rels), ("word/document.xml", xml.as_str())] {
        zip.start_file(name, options).map_err(|_| WordError::Package)?;
        zip.write_all(body.as_bytes()).map_err(|_| WordError::Package)?;
    }
    let bytes = zip.finish().map_err(|_| WordError::Package)?.into_inner();
    // Independent package reopening is mandatory before returning a copy.
    let preview = preview_docx(&bytes)?;
    if !preview.paragraphs.iter().map(String::as_str).eq(text.split('\n')) {
        return Err(WordError::Xml);
    }
    Ok(bytes)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_ui_KnowledgeWordPreviewBridge_nativeCreateTextCopy(
    env: jni::JNIEnv,
    _class: jni::objects::JClass,
    input: jni::objects::JByteArray,
) -> jni::sys::jbyteArray {
    let Ok(length) = env.get_array_length(&input) else { return std::ptr::null_mut() };
    if length < 0 || length as usize > MAX_EDIT_BYTES { return std::ptr::null_mut(); }
    let Ok(bytes) = env.convert_byte_array(&input) else { return std::ptr::null_mut() };
    let result = std::panic::catch_unwind(|| {
        create_text_docx(std::str::from_utf8(&bytes).ok()?).ok()
    }).ok().flatten();
    result.and_then(|bytes| env.byte_array_from_slice(&bytes).ok())
        .map(|value| value.into_raw()).unwrap_or(std::ptr::null_mut())
}

// The Android UI accepts only a bounded preview result. The original
// file remains with its provider; this does not import or edit an attachment.
#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_ui_KnowledgeWordPreviewBridge_nativePreview(
    mut env: jni::JNIEnv,
    _class: jni::objects::JClass,
    input: jni::objects::JByteArray,
) -> jni::sys::jstring {
    let Ok(length) = env.get_array_length(&input) else { return std::ptr::null_mut() };
    if length <= 0 || length as usize > MAX_PACKAGE { return std::ptr::null_mut(); }
    let Ok(bytes) = env.convert_byte_array(&input) else { return std::ptr::null_mut() };
    let result = std::panic::catch_unwind(|| {
        let preview = preview_docx(&bytes).ok()?;
        if preview.paragraphs.len() > 4_000 ||
            preview.paragraphs.iter().map(String::len).sum::<usize>() > 512 * 1024 {
            return None;
        }
        serde_json::to_string(&preview).ok()
    }).ok().flatten();
    result.and_then(|json| env.new_string(json).ok())
        .map(|value| value.into_raw()).unwrap_or(std::ptr::null_mut())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn package(body: &str, extra: Option<&str>) -> Vec<u8> {
        package_with_extra(body, extra.map(|name| (name, "x")))
    }

    fn package_with_extra(body: &str, extra: Option<(&str, &str)>) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default();
        for (name, content) in [("[Content_Types].xml", "<Types/>"), ("_rels/.rels", r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"/>"#), ("word/document.xml", body)] {
            writer.start_file(name, opts).unwrap();
            writer.write_all(content.as_bytes()).unwrap();
        }
        if let Some((name, content)) = extra {
            writer.start_file(name, opts).unwrap();
            writer.write_all(content.as_bytes()).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn body_keeps_unicode_empty_paragraphs_tabs_breaks_and_entities() {
        let xml = r#"<x:document xmlns:x="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><x:body><x:p><x:r><x:t xml:space="preserve"> 中文 &amp; A </x:t><x:tab/><x:t>B</x:t><x:br/><x:t>下一行</x:t></x:r></x:p><x:p/></x:body></x:document>"#;
        let preview = preview_docx(&package(xml, None)).unwrap();
        assert_eq!(preview.paragraphs, vec![" 中文 & A \tB\n下一行", ""]);
        assert!(preview.text_only);
    }

    #[test]
    fn external_relationships_fail_even_in_secondary_parts() {
        let body = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body/></w:document>"#;
        let external = format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="r1" Type="urn:link" Target="https://example.invalid/" TargetMode="External"/></Relationships>"#);
        let internal = format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="r1" Type="urn:image" Target="media/image.png"/></Relationships>"#);
        for path in ["word/_rels/document.xml.rels", "word/_rels/header1.xml.rels"] {
            assert_eq!(preview_docx(&package_with_extra(body, Some((path, &external)))), Err(WordError::UnsafePart));
            assert!(preview_docx(&package_with_extra(body, Some((path, &internal)))).is_ok());
        }
        // Real bypass: an external URI without TargetMode was previously
        // accepted, as was an explicit Internal label on an absolute URL.
        for target in ["https://example.invalid/a", "//example.invalid/a",
                       "file:///tmp/a", "https%3a%2f%2fexample.invalid",
                       "%2f%2fexample.invalid/a", "media/%255cfile", "media/%00a",
                       "", " media/a", "media/%xx"] {
            for mode in ["", r#" TargetMode="Internal""#] {
                let rel = format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="r1" Type="urn:image" Target="{target}"{mode}/></Relationships>"#);
                assert_eq!(preview_docx(&package_with_extra(body, Some(("word/_rels/document.xml.rels", &rel)))), Err(WordError::UnsafePart), "{target}");
            }
        }
        for target in ["../customXml/item1.xml", "/word/media/image.png", "media/a%20b.png"] {
            let rel = format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="r1" Type="urn:image" Target="{target}"/></Relationships>"#);
            assert!(preview_docx(&package_with_extra(body, Some(("word/_rels/document.xml.rels", &rel)))).is_ok(), "{target}");
        }
        let missing_target = format!(r#"<Relationships xmlns="{REL_NS}"><Relationship Id="r1" Type="urn:image"/></Relationships>"#);
        assert_eq!(preview_docx(&package_with_extra(body, Some(("word/_rels/document.xml.rels", &missing_target)))), Err(WordError::UnsafePart));
        let malformed = external.replace("External", "external");
        assert_eq!(preview_docx(&package_with_extra(body, Some(("word/_rels/document.xml.rels", &malformed)))), Err(WordError::UnsafePart));
    }

    #[test]
    fn edited_text_copy_preserves_all_authored_text_and_rejects_invalid_input() {
        let authored = " 中文 & <A> \tB\n\n末尾😀\n";
        let copy = create_text_docx(authored).unwrap();
        let readback = preview_docx(&copy).unwrap();
        assert_eq!(readback.paragraphs.join("\n"), authored);
        let archive = zip::ZipArchive::new(Cursor::new(&copy)).unwrap();
        assert_eq!(archive.len(), 3);
        assert_eq!(preview_docx(&create_text_docx("").unwrap()).unwrap().paragraphs, vec![""]);
        assert_eq!(create_text_docx("bad\u{0}"), Err(WordError::Xml));
        assert_eq!(create_text_docx(&"\n".repeat(MAX_EDIT_PARAGRAPHS)), Err(WordError::Bounds));
        assert_eq!(create_text_docx(&"a".repeat(MAX_EDIT_BYTES + 1)), Err(WordError::Bounds));
    }

    #[test]
    fn unsafe_package_and_missing_body_fail_closed() {
        let body = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body/></w:document>"#;
        for name in ["../outside", "word/vbaProject.bin", "word/embeddings/object.bin", "WORD/document.xml"] {
            assert_eq!(preview_docx(&package(body, Some(name))), Err(WordError::UnsafePart));
        }
        assert_eq!(preview_docx(&package("<!DOCTYPE document [<!ENTITY e 'x'>]><document/>", None)), Err(WordError::UnsafePart));
        assert!(preview_docx(&package("<document/>", None)).is_err());
    }
}
