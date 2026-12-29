#![allow(dead_code)]
mod parser;
mod tone;
mod vowels;

use parser::{parse_chart, Edge, EdgeKind};
use std::slice;
use tone::{Class, Ending};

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
        EdgeKind::InProgress { text, class_hint } => format!(
            r#"<span class="inprog">{}<small>⏳ {}</small></span>"#,
            esc(text), esc(class_hint)
        ),
        EdgeKind::BrokenLao { text, failed_after } => {
            let hint = failed_after.as_ref().map(|p| format!(" (started '{}')", esc(p))).unwrap_or_default();
            format!(r#"<span class="broken" title="Broken Lao{}">{}<small>broken{}</small></span>"#, hint, esc(text), hint)
        }
        EdgeKind::Valid(syl) => {
            let steps_attr: String = syl.steps.iter()
                .map(|st| format!("{}|{}|{}", esc(st.rule), esc(&st.detail), esc(&st.state)))
                .collect::<Vec<_>>().join(";;");
            let c_cls = match syl.class { Class::High => "c-high", Class::Mid => "c-mid", Class::Low => "c-low" };
            let ld_cls = match syl.ending { Ending::Live => "ld-live", _ => "ld-dead" };
            let len_cls = if matches!(syl.ending, Ending::DeadShort) || syl.vowel_note.contains("Short") { "len-short" } else { "len-long" };
            let t_cls = match syl.tone_name {
                "High" => "t-high", "Mid" => "t-mid", "Low" => "t-low",
                "Rising" => "t-rise", "Low-Rising" => "t-lowrise", _ => "t-fall",
            };
            format!(
                r#"<span class="tok {} {} {} {}" data-id="{}" data-tone="{}" data-steps="{}"><span class="lbl">{} {}</span><span class="glyph">{}</span></span>"#,
                c_cls, ld_cls, len_cls, t_cls, id, syl.tone_name, steps_attr, syl.tone_name, syl.pitch, esc(&syl.text)
            )
        }
    }
}

#[no_mangle]
pub extern "C" fn parse_html(ptr: *const u8, len: usize, step_limit: usize, strict_mode: usize) -> usize {
    let input = unsafe { std::str::from_utf8_unchecked(slice::from_raw_parts(ptr, len)) };
    let chars: Vec<char> = input.chars().collect();
    let total = chars.len();
    let is_stepping = step_limit > 0 && step_limit < total;
    let limit = if step_limit == 0 || step_limit > total { total } else { step_limit };
    let strict = strict_mode != 0;

    let chart = parse_chart(&chars, limit, is_stepping, strict);
    let mut html = String::new();
    let mut log = String::new();
    html.push_str(&format!(
        r#"<div class="meta">Chars: {}/{} | Mode: {} | Order: {}</div><div class="stream">"#,
        limit, total, if is_stepping { "Single-Step" } else { "Full" }, if strict { "Super-Strict" } else { "Lenient" }
    ));

    let mut pos = 0;
    let mut uid = 0;
    while pos < limit {
        let edges = &chart[pos];
        if edges.is_empty() { pos += 1; continue; }
        log.push_str(&format!("[{}..{}] {:?}\n", pos, edges[0].end, edges.iter().map(|e| &e.kind).collect::<Vec<_>>()));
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
    html.push_str(&format!(r#"</div><details style="margin-top:10px"><summary style="cursor:pointer;font-size:12px;color:#9da5b4">Debug Trace Log (copy-pasteable)</summary><pre style="font-size:11px;background:#181a1f;padding:8px;overflow:auto">{}</pre></details>"#, esc(&log)));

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