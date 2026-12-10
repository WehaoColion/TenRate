//! Local, inert OOXML reading layout. Never treats document text as markup.
use super::{WordError, WordPackage, WORD_NS, STRICT_WORD_NS, MAX_DEPTH, MAX_XML};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::{collections::HashMap, io::Read};
use xml::{attribute::OwnedAttribute, reader::{EventReader, XmlEvent}};

const MAX_HTML: usize = 16 * 1024 * 1024;
const MAX_IMAGE: u64 = 4 * 1024 * 1024;
const MAX_NODES: usize = 250_000;
#[derive(Default)]
struct Node {
    name: String,
    ns: String,
    attrs: Vec<OwnedAttribute>,
    text: String,
    children: Vec<Node>,
}
impl Node {
    fn w(&self, name: &str) -> bool { self.name == name && matches!(self.ns.as_str(), WORD_NS | STRICT_WORD_NS) }
    fn child(&self, name: &str) -> Option<&Node> { self.children.iter().find(|n| n.w(name)) }
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|a| a.name.local_name == name &&
            (matches!(a.name.namespace.as_deref(), Some(WORD_NS | STRICT_WORD_NS)) || a.name.namespace.is_none()))
            .map(|a| a.value.as_str())
    }
    fn val(&self, name: &str) -> Option<&str> { self.child(name)?.attr("val") }
}
fn parse(raw: &[u8]) -> Result<Node, WordError> {
    let source = std::str::from_utf8(raw).map_err(|_| WordError::Unsupported)?;
    if source.contains("<!DOCTYPE") || source.contains("<!ENTITY") { return Err(WordError::UnsafePart); }
    let mut stack = vec![Node::default()];
    let mut count = 0;
    for event in EventReader::new(raw) {
        match event.map_err(|_| WordError::Xml)? {
            XmlEvent::StartElement { name, attributes, .. } => {
                count += 1;
                if count > MAX_NODES || stack.len() > MAX_DEPTH { return Err(WordError::Bounds); }
                stack.push(Node { name: name.local_name, ns: name.namespace.unwrap_or_default(),
                    attrs: attributes, ..Default::default() });
            }
            XmlEvent::Characters(s) | XmlEvent::CData(s) | XmlEvent::Whitespace(s) =>
                stack.last_mut().ok_or(WordError::Xml)?.text.push_str(&s),
            XmlEvent::EndElement { .. } => {
                if stack.len() < 2 { return Err(WordError::Xml); }
                let node = stack.pop().ok_or(WordError::Xml)?;
                stack.last_mut().ok_or(WordError::Xml)?.children.push(node);
            }
            _ => {}
        }
    }
    let mut root = stack.pop().ok_or(WordError::Xml)?;
    if !stack.is_empty() || root.children.len() != 1 { return Err(WordError::Xml); }
    root.children.pop().ok_or(WordError::Xml)
}
fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;").replace('\'', "&#39;")
}
fn part(source: &mut WordPackage<'_>, path: &str, cap: u64) -> Result<Option<Vec<u8>>, WordError> {
    let Ok(mut item) = source.archive.by_name(path) else { return Ok(None); };
    if item.size() > cap { return Err(WordError::Bounds); }
    let size = item.size();
    let mut data = Vec::new();
    (&mut item).take(cap + 1).read_to_end(&mut data).map_err(|_| WordError::Package)?;
    if data.len() as u64 != size { return Err(WordError::Package); }
    Ok(Some(data))
}
type Css = std::collections::BTreeMap<&'static str, String>;
fn num(value: Option<&str>, lo: i32, hi: i32) -> Option<i32> {
    value?.parse::<i32>().ok().filter(|n| (lo..=hi).contains(n))
}
fn points(value: Option<&str>, lo: i32, hi: i32, unit: f64) -> Option<String> {
    Some(format!("{:.2}pt", f64::from(num(value, lo, hi)?) / unit))
}
fn set(css: &mut Css, key: &'static str, value: Option<String>) {
    if let Some(value) = value { css.insert(key, value); }
}
fn color(value: Option<&str>) -> Option<String> {
    let value = value?;
    (value.len() == 6 && value.bytes().all(|b| b.is_ascii_hexdigit())).then(|| format!("#{value}"))
}
fn enabled(n: &Node) -> bool { !matches!(n.attr("val"), Some("0" | "false" | "off")) }
fn props(p: &Node, css: &mut Css) {
    for n in &p.children {
        if !matches!(n.ns.as_str(), WORD_NS | STRICT_WORD_NS) { continue; }
        match n.name.as_str() {
            "b" => { css.insert("font-weight", if enabled(n) {"bold"} else {"normal"}.into()); }
            "i" => { css.insert("font-style", if enabled(n) {"italic"} else {"normal"}.into()); }
            "u" => { css.insert("text-decoration", if n.attr("val") == Some("none") {"none"} else {"underline"}.into()); }
            "strike" | "dstrike" => { if enabled(n) { css.insert("text-decoration", "line-through".into()); } }
            "sz" => set(css, "font-size", points(n.attr("val"), 2, 400, 2.0)),
            "color" => set(css, "color", color(n.attr("val"))),
            "shd" => set(css, "background-color", color(n.attr("fill"))),
            "highlight" => {
                if let Some(v) = n.attr("val").filter(|v| matches!(*v, "yellow" | "green" | "cyan" | "magenta" | "blue" | "red" | "black" | "white")) {
                    css.insert("background-color", v.into());
                }
            }
            "rFonts" => {
                let mut families = Vec::new();
                for key in ["eastAsia", "ascii", "hAnsi"] {
                    if let Some(v) = n.attr(key).filter(|v| !v.is_empty() && v.chars().count() <= 80 &&
                        v.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))) {
                        let family = format!("'{v}'");
                        if !families.contains(&family) { families.push(family); }
                    }
                }
                if !families.is_empty() { css.insert("font-family", format!("{},serif", families.join(","))); }
            }
            "vertAlign" => match n.attr("val") {
                Some("superscript") => { css.insert("vertical-align", "super".into()); css.insert("font-size", "70%".into()); }
                Some("subscript") => { css.insert("vertical-align", "sub".into()); css.insert("font-size", "70%".into()); }
                _ => {}
            },
            "jc" => {
                let v = match n.attr("val") { Some("center") => "center", Some("right" | "end") => "right",
                    Some("both" | "distribute") => "justify", _ => "left" };
                css.insert("text-align", v.into());
            }
            "ind" => {
                set(css, "margin-left", points(n.attr("left").or(n.attr("start")), -1000, 20000, 20.0));
                set(css, "margin-right", points(n.attr("right").or(n.attr("end")), -1000, 20000, 20.0));
                set(css, "text-indent", points(n.attr("firstLine"), 0, 10000, 20.0));
                if let Some(v) = points(n.attr("hanging"), 0, 10000, 20.0) { css.insert("text-indent", format!("-{v}")); }
            }
            "spacing" => {
                set(css, "margin-top", points(n.attr("before"), 0, 10000, 20.0));
                set(css, "margin-bottom", points(n.attr("after"), 0, 10000, 20.0));
                if n.attr("lineRule").unwrap_or("auto") == "auto" {
                    set(css, "line-height", num(n.attr("line"), 60, 2400).map(|v| format!("{:.3}", f64::from(v)/240.0)));
                } else { set(css, "line-height", points(n.attr("line"), 20, 2000, 20.0)); }
            }
            "pageBreakBefore" if enabled(n) => { css.insert("break-before", "page".into()); }
            _ => {}
        }
    }
}
// Preserve standalone section geometry for the reading and PDF adapters. Values
// are bounded twips from the document, converted to 1/72-inch PDF points.
fn page_attributes(body: &Node) -> String {
    let section = body.child("sectPr");
    let size = section.and_then(|s| s.child("pgSz"));
    let margin = section.and_then(|s| s.child("pgMar"));
    let twips = |n: Option<&Node>, key, min, max, default| {
        f64::from(num(n.and_then(|n| n.attr(key)), min, max).unwrap_or(default)) / 20.0
    };
    let w = twips(size, "w", 1440, 28800, 11906);
    let h = twips(size, "h", 1440, 28800, 16838);
    let m = |key| twips(margin, key, 0, 12000, 1440);
    format!(r#"data-page-width="{w:.2}" data-page-height="{h:.2}" data-left="{:.2}" data-right="{:.2}" data-top="{:.2}" data-bottom="{:.2}""#, m("left"), m("right"), m("top"), m("bottom"))
}

fn print_border(edge: Option<&Node>) -> String {
    let Some(edge) = edge.filter(|edge| !matches!(edge.attr("val"), None | Some("nil" | "none"))) else { return "0".into() };
    let width = f64::from(num(edge.attr("sz"), 1, 96).unwrap_or(4))/8.0;
    let color = color(edge.attr("color")).unwrap_or_else(|| "#000000".into());
    let stroke = match edge.attr("val") { Some("dashed") => "dashed", Some("dotted") => "dotted", Some("double") => "double", _ => "solid" };
    format!("{width:.2}pt {stroke} {color}")
}

fn drawing_size(n: &Node) -> Option<(f64, f64)> {
    if n.name == "extent" && matches!(n.ns.as_str(),
        "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" |
        "http://purl.oclc.org/ooxml/drawingml/wordprocessingDrawing") {
        let points = |key| n.attr(key)?.parse::<u32>().ok().filter(|v| (1..=18288000).contains(v)).map(|v| f64::from(v)/12700.0);
        return Some((points("cx")?,points("cy")?));
    }
    n.children.iter().find_map(drawing_size)
}

fn style(css: &Css) -> String {
    let value = css.iter().map(|(k,v)| format!("{k}:{v}")).collect::<Vec<_>>().join(";");
    format!(" style=\"{}\"", escape(&value))
}
// A mixed-media heading keeps its native accessible descendants. Only substitute
// a single name when every visible run can be represented by the same text.
fn heading_text(n: &Node, text: &mut String) -> bool {
    if n.w("t") {
        text.push_str(&n.text);
    } else if n.w("tab") {
        text.push('\t');
    } else if n.w("br") || n.w("cr") {
        text.push('\n');
    } else if n.w("p") || n.w("r") || n.w("ins") || n.w("hyperlink") {
        return n.children.iter().all(|child| heading_text(child, text));
    } else {
        return n.w("pPr") || n.w("rPr") || n.w("del") || n.w("instrText");
    }
    true
}

fn built_in_outline(name: &str) -> Option<u8> {
    let lower = name.to_ascii_lowercase();
    let digit = lower.strip_prefix("heading")?.trim();
    match digit.as_bytes() {
        [d @ b'1'..=b'9'] => Some(d - b'1'),
        _ => None,
    }
}

struct Renderer<'a, 'b> {
    source: &'a mut WordPackage<'b>,
    styles: HashMap<String, Node>,
    default_p: Css,
    default_r: Css,
    images: HashMap<String, String>,
    html: String,
}
impl Renderer<'_, '_> {
    fn push(&mut self, value: &str) -> Result<(), WordError> {
        if value.len() > MAX_HTML.saturating_sub(self.html.len()) { return Err(WordError::Bounds); }
        self.html.push_str(value); Ok(())
    }
    fn inherit(&self, id: &str, paragraph: &mut Css, run: &mut Css, depth: usize) {
        if depth >= 24 { return; }
        if let Some(n) = self.styles.get(id) {
            if let Some(parent) = n.val("basedOn") { self.inherit(parent, paragraph, run, depth + 1); }
            if let Some(p) = n.child("pPr") { props(p, paragraph); }
            if let Some(r) = n.child("rPr") { props(r, run); }
        }
    }
    fn heading_level(&self, pr: &Node) -> Option<u8> {
        let outline = |p: &Node| num(p.val("outlineLvl"), 0, 9).map(|n| n as u8);
        let mut level = outline(pr);
        let mut id = pr.val("pStyle");
        for _ in 0..24 {
            if level.is_some() { break; }
            let Some(name) = id else { break; };
            let style = self.styles.get(name);
            level = style.and_then(|s| s.child("pPr")).and_then(outline)
                .or_else(|| built_in_outline(name))
                .or_else(|| style.and_then(|s| s.val("name")).and_then(built_in_outline));
            id = style.and_then(|s| s.val("basedOn"));
        }
        // OOXML outline level 9 explicitly makes this body text.
        level.filter(|n| *n < 9).map(|n| n + 1)
    }
    fn paragraph(&mut self, n: &Node) -> Result<(), WordError> {
        let mut p = self.default_p.clone();
        let mut r = self.default_r.clone();
        if let Some(pr) = n.child("pPr") {
            if let Some(id) = pr.val("pStyle") { self.inherit(id, &mut p, &mut r, 0); }
            props(pr, &mut p);
        }
        let level = n.child("pPr").and_then(|pr| self.heading_level(pr));
        let tag = match level {
            Some(1) => "h1", Some(2) => "h2", Some(3) => "h3",
            Some(4) => "h4", Some(5) => "h5", Some(6) => "h6", _ => "p",
        };
        p.extend(r.clone());
        self.push(&format!("<{tag}"))?;
        if let Some(level) = level {
            if level > 6 { self.push(&format!(r#" role="heading" aria-level="{level}""#))?; }
            let mut text = String::new();
            if heading_text(n, &mut text) && !text.is_empty() {
                self.push(&format!(r#" aria-label="{}""#, escape(&text)))?;
            }
        }
        self.push(&style(&p))?;
        self.push(">")?;
        if n.children.iter().all(|c| c.w("pPr")) { self.push("<br/>")?; }
        for child in &n.children { if !child.w("pPr") { self.inline(child, &r)?; } }
        self.push(&format!("</{tag}>"))
    }
    fn inline(&mut self, n: &Node, inherited: &Css) -> Result<(), WordError> {
        if n.w("r") {
            let mut r = inherited.clone();
            if let Some(pr) = n.child("rPr") {
                if let Some(id) = pr.val("rStyle") { self.inherit(id, &mut Css::new(), &mut r, 0); }
                props(pr, &mut r);
            }
            self.push(&format!("<span{}>", style(&r)))?;
            for child in &n.children { if !child.w("rPr") { self.inline(child, &r)?; } }
            return self.push("</span>");
        }
        if n.w("t") { return self.push(&escape(&n.text)); }
        if n.w("tab") { return self.push("&#9;"); }
        if n.w("br") || n.w("cr") {
            return self.push(if n.attr("type") == Some("page") {"<span class=\"page-break\"></span>"} else {"<br/>"});
        }
        if n.w("drawing") || n.w("pict") {
            return self.picture(n);
        }
        if n.w("p") { return self.paragraph(n); }
        if n.w("del") || n.w("instrText") || n.w("rPr") { return Ok(()); }
        for child in &n.children { self.inline(child, inherited)?; }
        Ok(())
    }
    fn picture(&mut self, n: &Node) -> Result<(), WordError> {
        fn image_id(n: &Node) -> Option<&str> {
            if n.name == "blip" || n.name == "imagedata" {
                if let Some(id) = n.attrs.iter().find(|a| matches!(a.name.local_name.as_str(), "embed" | "id") &&
                    matches!(a.name.namespace.as_deref(), Some("http://schemas.openxmlformats.org/officeDocument/2006/relationships" | "http://purl.oclc.org/ooxml/officeDocument/relationships"))) {
                    return Some(&id.value);
                }
            }
            n.children.iter().find_map(image_id)
        }
        let Some(path) = image_id(n).and_then(|id| self.images.get(id)).cloned() else {
            return self.push("<span class=\"missing\">[未支持的绘图或图形对象]</span>");
        };
        let data = match part(self.source, &path, MAX_IMAGE) {
            Ok(Some(data)) => data,
            _ => return self.push("<span class=\"missing\">[图片超出预览限制或不可读取]</span>"),
        };
        let mime = if data.starts_with(b"\x89PNG\r\n\x1a\n") {"image/png"}
            else if data.starts_with(&[0xff,0xd8,0xff]) {"image/jpeg"}
            else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {"image/gif"}
            else { return self.push("<span class=\"missing\">[未支持的图片格式]</span>"); };
        let dimensions = drawing_size(n).map(|(w,h)|format!(r#" style="width:{w:.2}pt;height:{h:.2}pt""#)).unwrap_or_default();
        self.push(&format!(r#"<img alt="文档图片"{dimensions} src="data:{mime};base64,{}"/>"#, STANDARD.encode(data)))
    }
    fn block(&mut self, n: &Node) -> Result<(), WordError> {
        if n.w("p") { return self.paragraph(n); }
        if n.w("tbl") {
            let columns = n.child("tblGrid").map(|grid| {
                grid.children.iter().filter(|c| c.w("gridCol")).take(64)
                    .map(|c| num(c.attr("w"), 1, 30000).unwrap_or(0).to_string()).collect::<Vec<_>>().join(",")
            }).unwrap_or_default();
            self.push(&format!(r#"<table><tbody data-grid="{columns}">"#))?;
            let borders=n.child("tblPr").and_then(|p|p.child("tblBorders"));
            let rows: Vec<_> = n.children.iter().filter(|n|n.w("tr")).collect();
            for (r,row) in rows.iter().enumerate() {
                self.push("<tr>")?;
                let cells: Vec<_> = row.children.iter().filter(|n|n.w("tc")).collect();
                for (c,cell) in cells.iter().enumerate() {
                    let pr = cell.child("tcPr");
                    let span = pr.and_then(|p| p.val("gridSpan")).and_then(|v| num(Some(v), 1, 100)).unwrap_or(1);
                    let mut css = Css::new();
                    for (css_name,side,table_side) in [
                        ("border-left","left",if c==0 {"left"} else {"insideV"}),
                        ("border-right","right",if c+1==cells.len() {"right"} else {"insideV"}),
                        ("border-top","top",if r==0 {"top"} else {"insideH"}),
                        ("border-bottom","bottom",if r+1==rows.len() {"bottom"} else {"insideH"}),
                    ] {
                        let edge=pr.and_then(|p|p.child("tcBorders")).and_then(|b|b.child(side))
                            .or_else(||borders.and_then(|b|b.child(table_side)));
                        css.insert(css_name,print_border(edge));
                    }
                    if let Some(pr) = pr {
                        props(pr, &mut css);
                        if let Some(w) = pr.child("tcW").filter(|w| w.attr("type") == Some("dxa")) {
                            set(&mut css, "width", points(w.attr("w"), 0, 30000, 20.0));
                        }
                    }
                    self.push(&format!("<td colspan=\"{span}\"{}>", style(&css)))?;
                    for child in &cell.children { self.block(child)?; }
                    self.push("</td>")?;
                }
                self.push("</tr>")?;
            }
            return self.push("</tbody></table>");
        }
        if n.w("sdt") || n.w("sdtContent") || n.w("customXml") || n.w("ins") {
            for child in &n.children { self.block(child)?; }
        }
        Ok(())
    }
}
fn limitations(n: &Node, out: &mut std::collections::BTreeSet<&'static str>, inside_table: bool) {
    let feature = if n.w("headerReference") || n.w("footerReference") { Some("header_footer") }
        else if n.w("footnoteReference") || n.w("endnoteReference") { Some("footnote") }
        else if matches!(n.ns.as_str(),"http://schemas.openxmlformats.org/officeDocument/2006/math" |
            "http://purl.oclc.org/ooxml/officeDocument/math") { Some("equation") }
        else if n.w("fldSimple") || n.w("fldChar") || n.w("instrText") { Some("field") }
        else if n.w("pict") || n.name == "wsp" || n.name == "anchor" || n.w("object") { Some("shape") }
        else if n.w("vMerge") || (inside_table && n.w("tbl")) { Some("complex_table") }
        else if n.w("pPr") && n.child("sectPr").is_some() { Some("sections") }
        else { None };
    if let Some(f) = feature { out.insert(f); }
    for child in &n.children { limitations(child, out, inside_table || n.w("tbl")); }
}

pub(super) fn render(source: &mut WordPackage<'_>) -> Result<(String, Vec<&'static str>), WordError> {
    let doc = parse(&source.document)?;
    if !doc.w("document") { return Err(WordError::Unsupported); }
    let body = doc.child("body").ok_or(WordError::Xml)?;
    let mut styles = HashMap::new();
    let mut default_p = Css::new();
    let mut default_r = Css::new();
    if let Some(raw) = part(source, "word/styles.xml", MAX_XML as u64)? {
        let root = parse(&raw)?;
        if let Some(defaults) = root.child("docDefaults") {
            if let Some(p) = defaults.child("pPrDefault").and_then(|p| p.child("pPr")) { props(p, &mut default_p); }
            if let Some(r) = defaults.child("rPrDefault").and_then(|p| p.child("rPr")) { props(r, &mut default_r); }
        }
        for node in root.children {
            if node.w("style") {
                if let Some(id) = node.attr("styleId").map(str::to_owned) {
                    if node.attr("type") == Some("paragraph") && node.attr("default") == Some("1") {
                        if let Some(p) = node.child("pPr") { props(p, &mut default_p); }
                        if let Some(r) = node.child("rPr") { props(r, &mut default_r); }
                    }
                    styles.insert(id, node);
                }
            }
        }
    }
    let mut images = HashMap::new();
    if let Some(raw) = part(source, "word/_rels/document.xml.rels", 1024 * 1024)? {
        for n in parse(&raw)?.children {
            if n.ns != super::REL_NS || n.name != "Relationship" { continue; }
            if let (Some(id), Some(target), Some(kind)) = (n.attr("Id"), n.attr("Target"), n.attr("Type")) {
                if !kind.ends_with("/image") { continue; }
                let path = target.strip_prefix("/word/").unwrap_or(target);
                if path.starts_with("media/") && path.split('/').all(|s| !s.is_empty() && s != ".." && s != ".") {
                    images.insert(id.to_owned(), format!("word/{path}"));
                }
            }
        }
    }
    let mut r = Renderer { source, styles, default_p, default_r, images, html: String::new() };
    r.push(r#"<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'"><style>html{background:#e9e9e9}body{box-sizing:border-box;margin:12px auto;background:white;color:#161616;max-width:794px;min-height:95vh;padding:24px;font:12pt serif}p,h1,h2,h3,h4,h5,h6{white-space:pre-wrap;overflow-wrap:anywhere;margin:0 0 8pt;font:inherit}table{border-collapse:collapse;width:100%;margin:8pt 0}td{border:1px solid #888;padding:5pt;vertical-align:top}img{max-width:100%;height:auto}.missing{color:#666}.page-break{display:block;border-top:1px dashed #bbb;margin:20pt 0;break-after:page}@media print{html{background:white}body{margin:0;max-width:none;padding:0}.page-break{border:0}}</style></head>"#)?;
    r.push(&format!("<body {}>", page_attributes(body)))?;
    for child in &body.children { r.block(child)?; }
    r.push("</body></html>")?;
    let mut limits = std::collections::BTreeSet::new();
    limitations(body, &mut limits, false);
    Ok((r.html, limits.into_iter().collect()))
}
