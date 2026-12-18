// v3.0.2.11 Android - Give knowledge share images a distinct heading hierarchy.
// v2.23.2.38 Android - Skip math resources only for formula-free sticky notes.
// v2.23.2.37 Android - Preserve authored sticky-note line breaks only in note previews.
// v2.23.2.7 Android - Accept TeX whitespace while preserving dollar currency boundaries.
// Android answer behavior stays independent; Windows can reuse the safe math parser.
use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag, TagEnd};
use rand::RngCore;
use std::ops::Range;

const KATEX_CSS: &str = include_str!("desktop/assets/katex_v0.18.7_embedded.css");
const KATEX_JS: &str = include_str!("desktop/assets/katex_v0.18.7.min.js");

/// Only this trusted shell is executable. Answer text is parsed into safe HTML;
/// mathematical input reaches KaTeX as an escaped attribute, never JavaScript.
pub fn render_android_ai_answer_html(content: &str, dark_theme: bool) -> String {
    render_markdown_html(render_answer_body(content), dark_theme, "")
}

/// Sticky-note Enter is an authored line boundary, including Unicode task rows.
/// Keep the original text intact and reuse the same math and HTML safety policy.
pub fn render_android_sticky_note_html(content: &str, dark_theme: bool) -> String {
    render_markdown_html(render_markdown_body(content, true), dark_theme, "")
}

pub fn render_android_knowledge_share_html(markdown: &str) -> String {
    render_markdown_html(render_answer_body(markdown), false, KNOWLEDGE_SHARE_STYLES)
}

const KNOWLEDGE_SHARE_STYLES: &str = r#"
#android-ai-answer {line-height:1.5}
#android-ai-answer p {margin-bottom:.68em}
#android-ai-answer p:last-child {margin-bottom:0}
#android-ai-answer h1 {font-size:1.5em;font-weight:700;line-height:1.28;margin:.84em 0 .28em}
#android-ai-answer h2 {font-size:1.25em;font-weight:650;line-height:1.36;margin:.66em 0 .24em}
#android-ai-answer > :first-child {margin-top:0}
"#;

fn render_markdown_html(body: String, dark_theme: bool, styles: &str) -> String {
    let mut nonce_bytes = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut nonce_bytes);
    let nonce: String = nonce_bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let theme = if dark_theme { "dark" } else { "light" };
    // Look for the renderer's own marker after escaping untrusted text. Code,
    // currency and incomplete delimiters do not need the offline KaTeX payload.
    // Keep the nonce and readiness script even for plain desktop/Android readers.
    let has_math = body.contains("<span class=\"math-source ");
    let katex_css = if has_math { KATEX_CSS } else { "" };
    let katex_js = if has_math { KATEX_JS } else { "" };
    format!(
        r#"<!doctype html><html lang="zh-CN" data-theme="{theme}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'nonce-{nonce}'; style-src 'unsafe-inline'; font-src data:; img-src 'none'; media-src 'none'; connect-src 'none'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'"><title>AI 回答</title><style>{katex_css}
html,body{{margin:0;padding:0;background:transparent;color:#24272a;font:16px/1.75 system-ui,-apple-system,'Noto Sans CJK SC',sans-serif;overflow-wrap:anywhere}}html[data-theme=dark] body{{color:#e5e8ec}}main{{padding:2px 0 8px;min-width:0}}p{{margin:0 0 14px}}p:last-child{{margin-bottom:0}}h1,h2,h3,h4,h5,h6{{line-height:1.4;margin:20px 0 12px;font-size:1.15em}}h1{{font-size:1.4em}}h2{{font-size:1.25em}}ul,ol{{margin:10px 0 16px;padding-left:26px}}li{{margin:5px 0}}blockquote{{border-left:3px solid #8798a8;padding:2px 12px;margin:12px 0;opacity:.92}}pre{{max-width:100%;overflow:auto;white-space:pre;background:#8798a815;border:1px solid #8798a833;border-radius:8px;padding:12px;font:14px/1.6 ui-monospace,monospace}}code{{font:14px/1.6 ui-monospace,monospace;background:#8798a815;border-radius:3px;padding:1px 3px}}pre code{{padding:0;background:none}}table{{display:block;max-width:100%;overflow-x:auto;border-collapse:collapse;margin:14px 0}}th,td{{border:1px solid #8798a855;padding:7px 10px;text-align:left}}hr{{border:0;border-top:1px solid #8798a855;margin:18px 0}}.math-display{{display:block;max-width:100%;overflow-x:auto;overflow-y:hidden;padding:6px 0;margin:8px 0}}.math-inline{{display:inline;white-space:nowrap}}.math-source[data-math-error]{{white-space:pre-wrap;overflow-wrap:anywhere;font-family:ui-monospace,monospace}}.katex{{font-size:1.05em}}.katex-display{{margin:.35em 0}}.image-alt,.link-text{{color:inherit}}
{styles}</style></head><body><main id="android-ai-answer">{body}</main><script nonce="{nonce}">{katex_js}</script><script nonce="{nonce}">
(()=>{{let errors=0;const formulas=document.querySelectorAll('.math-source[data-latex]');for(const element of formulas){{const source=element.textContent;try{{katex.render(element.dataset.latex,element,{{displayMode:element.dataset.display==='true',throwOnError:true,trust:false,maxSize:20,maxExpand:1000,strict:'ignore',output:'htmlAndMathml'}});element.dataset.mathRendered='true';}}catch(error){{errors++;element.textContent=source;element.dataset.mathError='true';element.title='公式无法解析，已保留原文';}}}}document.documentElement.dataset.mathCount=String(formulas.length);document.documentElement.dataset.mathErrors=String(errors);document.documentElement.dataset.mathReady='true';document.dispatchEvent(new Event('android-ai-answer-ready'));}})();
</script></body></html>"#
    )
}

#[derive(Debug)]
struct Formula {
    latex: String,
    source: String,
    display: bool,
}

fn markdown_options() -> Options {
    Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS
}

/// Math delimiters inside Markdown code remain literal. HTML encountered later
/// is escaped as visible text; it never becomes an executable answer fragment.
fn protected_markdown_ranges(content: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut code_start = None;
    for (event, range) in Parser::new_ext(content, markdown_options()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(_)) => code_start = Some(range.start),
            Event::End(TagEnd::CodeBlock) => {
                ranges.push(code_start.take().unwrap_or(range.start)..range.end)
            }
            Event::Code(_) => ranges.push(range),
            _ => {}
        }
    }
    ranges.sort_by_key(|range| range.start);
    let mut merged: Vec<Range<usize>> = Vec::new();
    for range in ranges {
        if let Some(previous) = merged
            .last_mut()
            .filter(|previous| range.start <= previous.end)
        {
            previous.end = previous.end.max(range.end);
        } else {
            merged.push(range);
        }
    }
    merged
}

fn escaped_at(bytes: &[u8], position: usize) -> bool {
    let mut start = position;
    while start > 0 && bytes[start - 1] == b'\\' {
        start -= 1;
    }
    (position - start) % 2 == 1
}

fn formula_at(content: &str, position: usize, limit: usize) -> Option<(usize, Formula)> {
    let remaining = &content[position..limit];
    let (opening, closing, display) = if remaining.starts_with("\\[") {
        ("\\[", "\\]", true)
    } else if remaining.starts_with("\\(") {
        ("\\(", "\\)", false)
    } else if remaining.starts_with("$$") {
        ("$$", "$$", true)
    } else if remaining.starts_with('$') {
        ("$", "$", false)
    } else {
        return None;
    };
    if escaped_at(content.as_bytes(), position) {
        return None;
    }
    let start = position + opening.len();
    if opening == "$" && content[start..limit].chars().next()?.is_whitespace() {
        return None;
    }
    let mut search = start;
    while let Some(relative) = content[search..limit].find(closing) {
        let end = search + relative;
        if opening == "$" && content[start..end].contains('\n') {
            return None;
        }
        if escaped_at(content.as_bytes(), end) {
            search = end + closing.len();
            continue;
        }
        let latex = &content[start..end];
        let after = end + closing.len();
        // A dollar followed by a number is normally the next currency amount.
        // Incomplete or empty formulas stay as readable original text.
        if latex.trim().is_empty()
            || (opening == "$" && latex.chars().last().is_some_and(char::is_whitespace))
            || (opening == "$"
                && content[after..limit]
                    .chars()
                    .next()
                    .is_some_and(|ch| ch.is_ascii_digit()))
        {
            search = after;
            continue;
        }
        return Some((
            after,
            Formula {
                latex: latex.to_owned(),
                source: content[position..after].to_owned(),
                display,
            },
        ));
    }
    None
}

fn tokenize_math(content: &str) -> (String, String, Vec<Formula>) {
    let protected = protected_markdown_ranges(content);
    let mut prefix = "GTANDROIDMATHTOKEN".to_owned();
    while content.contains(&prefix) {
        prefix.push('X');
    }
    let mut output = String::with_capacity(content.len());
    let mut formulas = Vec::new();
    let mut position = 0;
    let mut range_index = 0;
    while position < content.len() {
        while range_index < protected.len() && protected[range_index].end <= position {
            range_index += 1;
        }
        if let Some(range) = protected
            .get(range_index)
            .filter(|range| range.start <= position)
        {
            output.push_str(&content[position..range.end]);
            position = range.end;
            continue;
        }
        let limit = protected
            .get(range_index)
            .map_or(content.len(), |range| range.start);
        if let Some((end, formula)) = formula_at(content, position, limit) {
            output.push_str(&format!("{prefix}{}Z", formulas.len()));
            formulas.push(formula);
            position = end;
        } else {
            let character = content[position..].chars().next().unwrap();
            output.push(character);
            position += character.len_utf8();
        }
    }
    (output, prefix, formulas)
}

fn formula_html(formula: &Formula) -> String {
    let display = if formula.display { "true" } else { "false" };
    let class = if formula.display {
        "math-display"
    } else {
        "math-inline"
    };
    format!(
        "<span class=\"math-source {class}\" data-display=\"{display}\" data-latex=\"{}\">{}</span>",
        escape_html(&formula.latex),
        escape_html(&formula.source)
    )
}

fn text_with_formulas<'a>(text: &str, prefix: &str, formulas: &[Formula]) -> Vec<Event<'a>> {
    let mut result = Vec::new();
    let mut remainder = text;
    while let Some(start) = remainder.find(prefix) {
        if start > 0 {
            result.push(Event::Text(CowStr::from(remainder[..start].to_owned())));
        }
        let tail = &remainder[start + prefix.len()..];
        let Some(end) = tail.find('Z') else {
            result.push(Event::Text(CowStr::from(remainder[start..].to_owned())));
            return result;
        };
        let Some(formula) = tail[..end]
            .parse::<usize>()
            .ok()
            .and_then(|index| formulas.get(index))
        else {
            result.push(Event::Text(CowStr::from(remainder[start..].to_owned())));
            return result;
        };
        result.push(Event::Html(CowStr::from(formula_html(formula))));
        remainder = &tail[end + 1..];
    }
    if !remainder.is_empty() {
        result.push(Event::Text(CowStr::from(remainder.to_owned())));
    }
    result
}

fn render_answer_body(content: &str) -> String {
    render_markdown_body(content, false)
}

fn render_markdown_body(content: &str, preserve_line_breaks: bool) -> String {
    let (markdown, prefix, formulas) = tokenize_math(content);
    let events = Parser::new_ext(&markdown, markdown_options()).flat_map(|event| match event {
        Event::Html(text) | Event::InlineHtml(text) => {
            text_with_formulas(&text, &prefix, &formulas)
        }
        Event::Start(Tag::Link { .. }) => vec![Event::Html("<span class=\"link-text\">".into())],
        Event::End(TagEnd::Link) => vec![Event::Html("</span>".into())],
        Event::Start(Tag::Image { .. }) => vec![Event::Html("<span class=\"image-alt\">".into())],
        Event::End(TagEnd::Image) => vec![Event::Html("</span>".into())],
        Event::TaskListMarker(done) => vec![Event::Text(if done { "☑ " } else { "☐ " }.into())],
        Event::Text(text) => text_with_formulas(&text, &prefix, &formulas),
        Event::SoftBreak if preserve_line_breaks => vec![Event::HardBreak],
        other => vec![other],
    });
    let mut body = String::new();
    html::push_html(&mut body, events);
    body
}

/// Windows ordinary knowledge paragraphs opt in only when math is present.
/// Keep Markdown links as parser events so HTML serialization escapes their
/// attributes; raw HTML and non-HTTP(S) links never become active content.
#[cfg(target_os = "windows")]
pub fn render_windows_knowledge_math_body(content: &str) -> Option<String> {
    // Fall back to the existing bounded renderer for oversized source text.
    if content.len() > 4_000_000 {
        return None;
    }
    let (markdown, prefix, formulas) = tokenize_math(content);
    if formulas.is_empty() {
        return None;
    }
    // A dollar/TeX sequence in a link destination or tooltip is URL/title
    // syntax, not visible math. Let the existing renderer parse the original
    // block so those values (including Markdown escapes) stay unchanged.
    if Parser::new_ext(&markdown, markdown_options()).any(|event| {
        matches!(event, Event::Start(Tag::Link { dest_url, title, .. })
            if dest_url.contains(&prefix) || title.contains(&prefix))
    }) {
        return None;
    }
    let mut links = Vec::new();
    let events = Parser::new_ext(&markdown, markdown_options()).flat_map(|event| match event {
        Event::Html(text) | Event::InlineHtml(text) => {
            text_with_formulas(&text, &prefix, &formulas)
        }
        Event::Start(tag @ Tag::Link { .. }) => {
            let allowed = match &tag {
                Tag::Link { dest_url, .. } => {
                    !dest_url.chars().any(char::is_control)
                        && url::Url::parse(dest_url).is_ok_and(|url| {
                            matches!(url.scheme(), "http" | "https")
                                && url.host_str().is_some()
                                && url.username().is_empty()
                                && url.password().is_none()
                        })
                }
                _ => false,
            };
            links.push(allowed);
            if allowed {
                vec![Event::Start(tag)]
            } else {
                vec![Event::Html("<span>".into())]
            }
        }
        Event::End(TagEnd::Link) => {
            if links.pop().unwrap_or(false) {
                vec![Event::End(TagEnd::Link)]
            } else {
                vec![Event::Html("</span>".into())]
            }
        }
        Event::Start(Tag::Image { .. }) => vec![Event::Html("<span>".into())],
        Event::End(TagEnd::Image) => vec![Event::Html("</span>".into())],
        Event::TaskListMarker(done) => vec![Event::Text(if done { "☑ " } else { "☐ " }.into())],
        Event::Text(text) => text_with_formulas(&text, &prefix, &formulas),
        other => vec![other],
    });
    let mut body = String::new();
    html::push_html(&mut body, events);
    if body.len() > 4_000_000 {
        Some("<p data-gridtimer-security-blocked=\"oversized\">文档内容超过安全上限，当前未加载。</p>".into())
    } else {
        Some(body)
    }
}

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knowledge_share_keeps_heading_levels_and_literal_markers_in_code() {
        let html = render_android_knowledge_share_html(
            "# 第一节\n\n## 小节\n\n正文\n\n# **第二节**\n\n## 另一小节\n\n```text\n# 代码行\n```\n\n\\(x^2\\)",
        );
        let (_, main) = html.split_once("<main id=\"android-ai-answer\">").unwrap();
        let (body, _) = main.split_once("</main>").unwrap();
        let mut rest = body;
        for element in [
            "<h1>第一节</h1>",
            "<h2>小节</h2>",
            "<p>正文</p>",
            "<h1><strong>第二节</strong></h1>",
            "<h2>另一小节</h2>",
            "# 代码行\n</code></pre>",
            "data-latex=\"x^2\"",
        ] {
            rest = rest
                .split_once(element)
                .unwrap_or_else(|| panic!("missing {element} in {body}"))
                .1;
        }
    }

    #[test]
    fn plain_ai_answers_keep_reader_bootstrap_without_embedding_katex() {
        for source in [
            "## 回答\n\n第一行\n第二行",
            "金额 $100 and $200\n\n`$x$`\n\n```latex\n\\[a\\]\n```\n\n\\[未闭合",
            "<span class=\"math-source math-inline\" data-latex=\"x\">raw</span>",
        ] {
            for dark in [false, true] {
                let page = render_android_ai_answer_html(source, dark);
                assert!(!page.contains(KATEX_CSS));
                assert!(!page.contains(KATEX_JS));
                assert!(page.contains("<main id=\"android-ai-answer\">"));
                assert!(page.contains("mathReady='true'"));
                assert!(page.contains("android-ai-answer-ready"));
                let nonce = page
                    .split("<script nonce=\"")
                    .nth(1)
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap();
                assert_eq!(nonce.len(), 32);
                assert!(page.contains(&format!("script-src 'nonce-{nonce}'")));
            }
        }
    }

    #[test]
    fn ai_answers_keep_offline_assets_for_each_math_syntax_and_parse_errors() {
        for source in [
            r"$x$",
            r"$$x$$",
            r"\( x \)",
            r"\[x\]",
            r"\(\unknowncmd{x}\)",
        ] {
            let page = render_android_ai_answer_html(source, false);
            assert!(page.contains("<span class=\"math-source "));
            assert!(page.contains(KATEX_CSS));
            assert!(page.contains(KATEX_JS));
            assert!(page.contains("element.textContent=source"));
        }
    }

    #[test]
    fn sticky_note_plain_preview_omits_katex_payload_but_preserves_readiness() {
        let plain = render_android_sticky_note_html("第一行\n第二行\n- [ ] 待办", false);
        assert!(plain.contains("第一行<br />\n第二行"));
        assert!(plain.contains("☐ 待办"));
        assert!(!plain.contains(KATEX_CSS));
        assert!(!plain.contains(KATEX_JS));
        assert!(plain.contains("android-ai-answer-ready"));
        assert!(plain.contains("mathReady='true'"));

        let math = render_android_sticky_note_html("第一行\n\\(x^2\\)", true);
        assert!(math.contains("class=\"math-source "));
        assert!(math.contains(KATEX_CSS));
        assert!(math.contains(KATEX_JS));
    }

    #[test]
    fn sticky_note_preview_preserves_authored_lines_and_unicode_task_rows() {
        let lines = [
            "☐ 更新论文",
            "□ 更新视频",
            "☑ 整理房源",
            "普通一行",
            "下一行中文😀",
        ];
        for newline in ["\n", "\r\n"] {
            let source = lines.join(newline);
            let original = source.clone();
            let body = render_markdown_body(&source, true);
            assert_eq!(body.matches("<br />").count(), lines.len() - 1);
            for pair in lines.windows(2) {
                assert!(body.contains(&format!("{}<br />\n{}", pair[0], pair[1])));
            }
            assert_eq!(source, original);
        }
    }

    #[test]
    fn sticky_note_preview_keeps_list_code_and_explicit_break_boundaries() {
        let body = render_markdown_body(
            "- [ ] 第一项\n- [x] 第二项\n  - [ ] 子项\n\n- 普通列表\n- 另一项\n\n硬换行  \n下一行\n\n```text\n☐ 代码第一行\n☐ 代码第二行\n```",
            true,
        );
        assert_eq!(body.matches("<li>").count(), 5);
        assert!(body.contains("☐ 第一项"));
        assert!(body.contains("☑ 第二项"));
        assert!(body.contains("☐ 子项"));
        assert_eq!(body.matches("<br />").count(), 1);
        assert!(body.contains("硬换行<br />\n下一行"));
        let code = body
            .split("<pre><code")
            .nth(1)
            .unwrap()
            .split("</code></pre>")
            .next()
            .unwrap();
        assert!(code.contains("☐ 代码第一行\n☐ 代码第二行\n"));
        assert!(!code.contains("<br"));
    }

    #[test]
    fn sticky_note_preview_preserves_math_and_keeps_untrusted_html_inert() {
        let source = "公式前一行\n公式前二行\n\n\\[\nA = P \\times (1+r)^n\n\\]\n\n公式后一行\n公式后二行\n<script>bad()</script>\n<img src='https://example.invalid/pixel'>";
        let body = render_markdown_body(source, true);
        assert!(body.contains("公式前一行<br />\n公式前二行"));
        assert!(body.contains("公式后一行<br />\n公式后二行"));
        assert_eq!(body.matches("class=\"math-source ").count(), 1);
        assert_eq!(body.matches("data-display=\"true\"").count(), 1);
        let formula = body
            .split("data-latex=\"")
            .nth(1)
            .unwrap()
            .split('\"')
            .next()
            .unwrap();
        assert!(formula.contains("A = P \\times (1+r)^n"));
        assert!(!formula.contains("<br"));
        assert!(!body.contains("<script"));
        assert!(!body.contains("<img"));
        assert!(body.contains("&lt;script&gt;"));
        assert!(body.contains("&lt;img"));
    }

    #[test]
    fn sticky_note_line_break_policy_is_isolated_from_default_markdown() {
        let source = "第一行\n第二行\n\n另一段";
        for dark_theme in [false, true] {
            let sticky = render_android_sticky_note_html(source, dark_theme);
            let default = render_android_ai_answer_html(source, dark_theme);
            let main = |html: String| {
                html.split("<main id=\"android-ai-answer\">")
                    .nth(1)
                    .unwrap()
                    .split("</main>")
                    .next()
                    .unwrap()
                    .to_owned()
            };
            assert!(main(sticky).contains("第一行<br />\n第二行"));
            let default_body = main(default);
            assert!(default_body.contains("第一行\n第二行"));
            assert!(!default_body.contains("<br"));
        }
    }

    #[test]
    fn android_math_render_supports_all_delimiters_and_markdown() {
        let body = render_answer_body("## 复利\n\n**基本公式**\n\n\\[\nA = P \\times (1 + r)^n\n\\]\n\n- \\(A\\)：最终金额\n- $P$：本金\n\n$$\\frac{1}{2} + \\sqrt{x}$$");
        assert!(body.contains("<h2>复利</h2>"));
        assert!(body.contains("<strong>基本公式</strong>"));
        assert_eq!(body.matches("class=\"math-source ").count(), 4);
        assert_eq!(body.matches("data-display=\"true\"").count(), 2);
        assert!(body.contains("A = P \\times (1 + r)^n"));
        assert!(body.contains("<ul>"));
    }

    #[test]
    fn android_math_render_preserves_code_escapes_currency_and_incomplete_source() {
        let source = "`\\(x\\)` and `$q$`\n\n```latex\n\\[x^2\\]\n$$y$$\n```\n\n\\$20 and $30\n\n\\[not closed";
        let body = render_answer_body(source);
        assert!(!body.contains("class=\"math-source "));
        assert!(body.contains("<code>\\(x\\)</code>"));
        assert!(body.contains("\\[x^2\\]"));
        assert!(body.contains("$$y$$"));
        assert!(body.contains("$20 and $30"));
        let (_, _, formulas) = tokenize_math("$100 and $200; \\(a_b^2\\)");
        assert_eq!(formulas.len(), 1);
        assert_eq!(formulas[0].latex, "a_b^2");
    }

    #[test]
    fn android_math_render_accepts_parenthesized_whitespace_without_treating_currency_as_math() {
        let source = "正文 \\( x_i^2 \\) 和 \\(\n r = 0.05\n\\)。金额 $100 and $200；美元分隔的跨行 $x\n+y$ 保留。空公式 \\( \n \\) 保留。";
        let (tokenized, _, formulas) = tokenize_math(source);
        assert_eq!(formulas.len(), 2);
        assert_eq!(formulas[0].latex.trim(), "x_i^2");
        assert_eq!(formulas[0].source, "\\( x_i^2 \\)");
        assert_eq!(formulas[1].latex.trim(), "r = 0.05");
        assert_eq!(formulas[1].source, "\\(\n r = 0.05\n\\)");
        assert!(tokenized.contains("$100 and $200"));
        assert!(tokenized.contains("$x\n+y$"));
        assert!(tokenized.contains("\\( \n \\)"));
        assert_eq!(
            render_answer_body(source)
                .matches("class=\"math-source ")
                .count(),
            2
        );
    }

    #[test]
    fn android_math_render_rejects_answer_html_and_external_resources() {
        let source = "<script nonce=\"x\">alert(1)</script>\n\n<img src=\"https://example.invalid/a\" onerror=\"alert(2)\">\n\n![外部图片](https://example.invalid/b) [链接](javascript:alert(3))\n\n\\(\\href{javascript:alert(4)}{x}\\)";
        let body = render_answer_body(source);
        assert!(!body.contains("<script"));
        assert!(!body.contains("<img"));
        assert!(!body.contains("href="));
        assert!(body.contains("&lt;script"));
        assert!(body.contains("外部图片"));
        assert!(body.contains("data-latex=\"\\href{javascript:alert(4)}{x}\""));
    }

    #[test]
    fn android_math_render_cannot_escape_formula_attributes_and_does_not_mutate_source() {
        let source = "\\[\\text{\"</span><script>alert(1)</script> & 原文}\\]".to_owned();
        let original = source.clone();
        let body = render_answer_body(&source);
        assert!(!body.contains("<script>"));
        assert!(body.contains("&quot;&lt;/span&gt;&lt;script&gt;"));
        assert_eq!(source, original);
        let (_, _, formulas) = tokenize_math(&source);
        assert_eq!(formulas[0].source, source);
    }

    #[test]
    fn android_math_render_keeps_a_malformed_formula_readable_without_losing_other_content() {
        let body = render_answer_body(
            "前文 \\(\\unknowncmd{x}\\) 后文\n\nGTANDROIDMATHTOKEN0Z\n\n\\(x+1\\)",
        );
        assert_eq!(body.matches("class=\"math-source ").count(), 2);
        assert!(body.contains("\\(\\unknowncmd{x}\\)"));
        assert!(body.contains("GTANDROIDMATHTOKEN0Z"));
        assert!(body.contains("前文"));
        assert!(body.contains("后文"));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_knowledge_math_preserves_http_links_and_denies_active_untrusted_content() {
        let source = "\\(x\\) [官方](https://example.test/reference?q=one&n=two) [HTTP](http://example.test/plain) [危险](javascript:alert(1)) [凭据](https://user:password@example.test/)\n\n<script>alert(2)</script>\n\n![外图](https://example.test/a.png)";
        let body = render_windows_knowledge_math_body(source).unwrap();
        assert!(body.contains("href=\"https://example.test/reference?q=one&amp;n=two\""));
        assert!(body.contains("href=\"http://example.test/plain\""));
        assert!(!body.contains("href=\"javascript:"));
        assert!(!body.contains("href=\"https://user:"));
        assert!(!body.contains("<script>"));
        assert!(!body.contains("<img"));
        assert!(body.contains("&lt;script&gt;"));
        assert!(body.contains("危险"));
        assert!(body.contains("凭据"));
        assert!(body.contains("外图"));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_knowledge_math_keeps_invalid_formula_source_and_does_not_mutate_input() {
        let source = "前文 \\(\\unknowncmd{x}\\) 后文\n\n\\[A=P(1+r)^n\\]\n\n\\[未闭合";
        let original = source.to_owned();
        let body = render_windows_knowledge_math_body(source).unwrap();
        assert!(body.contains("data-display=\"false\""));
        assert!(body.contains("data-display=\"true\""));
        assert!(body.contains("\\(\\unknowncmd{x}\\)"));
        assert!(body.contains("未闭合"));
        assert_eq!(source, original);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_knowledge_code_currency_and_empty_math_use_existing_renderer() {
        for source in [
            "`\\(x\\)` and `$q$`\n\n```latex\n\\[x^2\\]\n$$y$$\n```",
            "金额 $100 and $200，\\$20 and $30",
            "未闭合 \\[x，空公式 \\( \\)",
            "正文 [原链接](https://example.test/) **强调**",
        ] {
            assert!(render_windows_knowledge_math_body(source).is_none());
        }
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_knowledge_math_never_rewrites_link_destinations_or_titles() {
        for source in [
            "\\(P\\) [参考](https://example.test/path/$x$)",
            "\\[A=P\\] [参考](https://example.test/ \"$x$\")",
            "\\(P\\) [参考](https://example.test/ \"\\(x\\)\")",
            "\\(P\\) [参考][r]\n\n[r]: https://example.test/path/$x$ \"来源\"",
        ] {
            let original = source.to_owned();
            assert!(render_windows_knowledge_math_body(source).is_none());
            assert_eq!(source, original);
        }
        let encoded = "\\(P\\) [参考](https://example.test/path/%24x%24?q=one&n=two)";
        let body = render_windows_knowledge_math_body(encoded).unwrap();
        assert!(body.contains("href=\"https://example.test/path/%24x%24?q=one&amp;n=two\""));
        assert!(!body.contains("GTANDROIDMATHTOKEN"));
    }
}
