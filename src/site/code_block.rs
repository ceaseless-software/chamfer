use crate::styles::page as s;
use std::sync::OnceLock;
use syntect::{
    parsing::{ParseState, Scope, ScopeStack, SyntaxSet},
    util::LinesWithEndings,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HighlightTone {
    Neutral,
    Good,
    Bad,
}

fn syntax_set() -> &'static SyntaxSet {
    static SS: OnceLock<SyntaxSet> = OnceLock::new();
    SS.get_or_init(SyntaxSet::load_defaults_newlines)
}

fn escape_html(input: &str, out: &mut String) {
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
}

fn scope_class(scopes: &[Scope]) -> Option<&'static str> {
    for scope in scopes.iter().rev() {
        let s = scope.build_string();
        if s.starts_with("comment") {
            return Some("hl-c");
        }
        if s.starts_with("invalid") {
            return Some("hl-e");
        }
        if s.starts_with("string") {
            return Some("hl-s");
        }
        if s.starts_with("constant.numeric")
            || s.starts_with("constant.language")
            || s.starts_with("constant.other.color")
        {
            return Some("hl-n");
        }
        if s.starts_with("keyword")
            || s.starts_with("storage")
            || s.starts_with("entity.other.attribute-name.class")
            || s.starts_with("meta.at-rule")
        {
            return Some("hl-k");
        }
        if s.starts_with("entity.name.type")
            || s.starts_with("entity.name.struct")
            || s.starts_with("entity.name.enum")
            || s.starts_with("entity.name.class")
            || s.starts_with("entity.name.tag")
            || s.starts_with("support.type")
        {
            return Some("hl-t");
        }
        if s.starts_with("entity.name.function")
            || s.starts_with("support.function")
            || s.starts_with("entity.other.attribute-name")
        {
            return Some("hl-f");
        }
        if s.starts_with("variable") || s.starts_with("support.constant") {
            return Some("hl-v");
        }
    }
    None
}

pub fn highlight_code(
    code: &str,
    ext: &str,
    focus_lines: &[usize],
    focus_tone: HighlightTone,
) -> String {
    let ss = syntax_set();
    let syntax = ss
        .find_syntax_by_extension(ext)
        .unwrap_or_else(|| ss.find_syntax_plain_text());
    let mut state = ParseState::new(syntax);
    let mut stack = ScopeStack::new();
    let mut out = String::with_capacity(code.len() * 3);

    for (idx, line) in LinesWithEndings::from(code).enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        let is_err_line = trimmed.starts_with("css-kit error:")
            || trimmed.starts_with("css-kit js error:")
            || trimmed.starts_with("error:");
        let is_focus = focus_lines.contains(&line_no);

        let row_class = if is_focus {
            match focus_tone {
                HighlightTone::Neutral => s::CODE_LINE_FOCUS,
                HighlightTone::Good => s::CODE_LINE_GOOD,
                HighlightTone::Bad => s::CODE_LINE_BAD,
            }
        } else if is_err_line {
            s::CODE_LINE_BAD
        } else {
            s::CODE_LINE
        };

        out.push_str("<span class=\"");
        out.push_str(row_class);
        out.push_str("\"><span class=\"");
        out.push_str(s::CODE_LINE_NUM);
        out.push_str("\" aria-hidden=\"true\">");
        out.push_str(&line_no.to_string());
        out.push_str("</span><span class=\"");
        out.push_str(s::CODE_LINE_TEXT);
        out.push_str("\">");

        if is_err_line {
            out.push_str("<span class=\"hl-e\">");
            escape_html(trimmed, &mut out);
            out.push_str("</span>");
        } else if let Ok(ops) = state.parse_line(line, ss) {
            let mut cursor = 0usize;
            for (offset, op) in ops {
                let end = offset.min(trimmed.len());
                if end > cursor {
                    let slice = &trimmed[cursor..end];
                    if let Some(cls) = scope_class(stack.as_slice()) {
                        out.push_str("<span class=\"");
                        out.push_str(cls);
                        out.push_str("\">");
                        escape_html(slice, &mut out);
                        out.push_str("</span>");
                    } else {
                        escape_html(slice, &mut out);
                    }
                    cursor = end;
                }
                let _ = stack.apply(&op);
            }
            if cursor < trimmed.len() {
                let slice = &trimmed[cursor..];
                if let Some(cls) = scope_class(stack.as_slice()) {
                    out.push_str("<span class=\"");
                    out.push_str(cls);
                    out.push_str("\">");
                    escape_html(slice, &mut out);
                    out.push_str("</span>");
                } else {
                    escape_html(slice, &mut out);
                }
            }
        } else {
            escape_html(trimmed, &mut out);
        }

        out.push_str("</span></span>");
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_rust_with_line_numbers_focus_and_no_inline_styles() {
        let sample = "pub struct Dialog<R> {\n    pub id: String,\n}\n";
        let html = highlight_code(sample, "rs", &[2], HighlightTone::Good);
        assert!(html.contains("aria-hidden=\"true\">1</span>"));
        assert!(html.contains("aria-hidden=\"true\">2</span>"));
        assert!(html.contains("aria-hidden=\"true\">3</span>"));
        assert!(html.contains("&lt;R&gt;"));
        assert!(html.contains("hl-k"));
        assert!(html.contains(s::CODE_LINE_GOOD));
        assert!(!html.contains("style="));
    }

    #[test]
    fn marks_compiler_error_lines_with_hl_e() {
        let sample = ".btn { background: #3b82f6; }\n\ncss-kit error: btn.module.css: disallowed";
        let html = highlight_code(sample, "css", &[1], HighlightTone::Bad);
        assert!(html.contains(s::CODE_LINE_BAD));
        assert!(html.contains("<span class=\"hl-e\">css-kit error:"));
    }
}
