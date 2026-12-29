#![allow(dead_code)]
mod parser;
mod tone;

use parser::{parse_chart, Edge, EdgeKind};
use std::slice;

static mut OUT_BUF: Vec<u8> = Vec::new();

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn render_edge(e: &Edge, id: usize) -> String {
    match &e.kind {
        EdgeKind::NonLao(t) => format!(r#"<span class="nonlao">{}</span>"#, esc(t)),
        EdgeKind::BrokenLao { text, failed_after } => {
            let hint = failed_after
                .as_ref()
                .map(|p| format!(" (started '{}')", esc(p)))
                .unwrap_or_default();
            format!(
                r#"<span class="broken" title="Broken Lao{}">{}<small>broken{}</small></span>"#,
                hint, esc(text), hint
            )
        }
        EdgeKind::Valid(syl) => {
            let steps_attr: String = syl
                .steps
                .iter()
                .map(|st| format!("{}|{}|{}", esc(st.rule), esc(&st.detail), esc(&st.state)))
                .collect::<Vec<_>>()
                .join(";;");
            let cls = match syl.class {
                tone::Class::High => "c-high",
                tone::Class::Mid => "c-mid",
                tone::Class::Low => "c-low",
            };
            format!(
                r#"<ruby class="syl {}" data-id="{}" data-steps="{}">{}<rt>{} {}</rt></ruby>"#,
                cls, id, steps_attr, esc(&syl.text), syl.tone_name, syl.pitch
            )
        }
    }
}

#[no_mangle]
pub extern "C" fn parse_html(ptr: *const u8, len: usize, step_limit: usize) -> usize {
    let input = unsafe { std::str::from_utf8_unchecked(slice::from_raw_parts(ptr, len)) };
    let chars: Vec<char> = input.chars().collect();
    let total = chars.len();
    let limit = if step_limit == 0 || step_limit > total { total } else { step_limit };

    let chart = parse_chart(&chars, limit);
    let mut html = String::new();
    html.push_str(&format!(
        r#"<div class="meta">Chars: {}/{} | Active frontier: {}</div><div class="stream">"#,
        limit, total, limit
    ));

    let mut pos = 0;
    let mut uid = 0;
    while pos < limit {
        let edges = &chart[pos];
        if edges.is_empty() {
            pos += 1;
            continue;
        }
        if edges.len() == 1 {
            uid += 1;
            html.push_str(&render_edge(&edges[0], uid));
            pos = edges[0].end;
        } else {
            html.push_str(r#"<span class="fork" title="Ambiguous parse paths">"#);
            let mut max_end = pos + 1;
            for e in edges {
                uid += 1;
                max_end = max_end.max(e.end);
                html.push_str(r#"<span class="branch">"#);
                html.push_str(&render_edge(e, uid));
                if e.end < limit && !chart[e.end].is_empty() {
                    uid += 1;
                    html.push_str(&render_edge(&chart[e.end][0], uid));
                    max_end = max_end.max(chart[e.end][0].end);
                }
                html.push_str("</span>");
            }
            html.push_str("</span>");
            pos = max_end;
        }
    }

    if limit < total {
        let rest: String = chars[limit..].iter().collect();
        html.push_str(&format!(r#"<span class="unparsed">{}</span>"#, esc(&rest)));
    }
    html.push_str("</div>");

    unsafe {
        let buf = std::ptr::addr_of_mut!(OUT_BUF);
        *buf = html.into_bytes();
        (*buf).len()
    }
}

#[no_mangle]
pub extern "C" fn out_ptr() -> *const u8 {
    unsafe { (*std::ptr::addr_of!(OUT_BUF)).as_ptr() }
}
