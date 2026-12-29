use crate::tone::{is_sonorant_low, single_class, Class, Syllable};
use crate::vowels::match_rhyme;

#[derive(Clone, Debug)]
pub enum EdgeKind {
    Valid(Syllable),
    InProgress { text: String, class_hint: String },
    BrokenLao { text: String, failed_after: Option<String> },
    NonLao(String),
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub start: usize,
    pub end: usize,
    pub kind: EdgeKind,
}

pub fn is_lao_char(c: char) -> bool { ('\u{0E80}'..='\u{0EFF}').contains(&c) }
pub fn is_leading_vowel(c: char) -> bool { matches!(c, 'ເ' | 'ແ' | 'ໂ' | 'ໃ' | 'ໄ') }
pub fn is_tone(c: char) -> bool { matches!(c, '່' | '້' | '໊' | '໋') }
pub fn is_final_cons(c: char) -> bool { matches!(c, 'ກ' | 'ງ' | 'ດ' | 'ນ' | 'ບ' | 'ມ' | 'ຍ' | 'ວ') }

pub fn is_strict_initial(chars: &[char], p: usize) -> bool {
    is_leading_vowel(chars[p]) || matches!(chars[p], 'ໜ' | 'ໝ')
        || (chars[p] == 'ຫ' && p + 1 < chars.len() && chars[p + 1] == '\u{0EBC}')
}

fn valid_onset(chars: &[char]) -> bool {
    match chars.len() {
        1 => single_class(chars[0]).is_some(),
        2 => (chars[0] == 'ຫ' && (is_sonorant_low(chars[1]) || chars[1] == '\u{0EBC}'))
            || (matches!(chars[0], 'ກ' | 'ຂ' | 'ຄ') && chars[1] == 'ວ')
            || (matches!(chars[0], 'ກ' | 'ຂ' | 'ຄ' | 'ປ' | 'ຜ' | 'ພ' | 'ຕ') && matches!(chars[1], 'ລ' | 'ຣ' | '\u{0EBC}')),
        _ => false,
    }
}

pub fn match_syllables_at(chars: &[char], pos: usize, limit: usize, strict: bool) -> Vec<Edge> {
    let mut out = Vec::new();
    if pos >= limit || !is_lao_char(chars[pos]) { return out; }
    let has_lead = is_leading_vowel(chars[pos]);
    let lead = if has_lead { Some(chars[pos]) } else { None };
    let c_start = if has_lead { pos + 1 } else { pos };

    for onset_len in 1..=2 {
        if c_start + onset_len > limit { break; }
        let onset = &chars[c_start..c_start + onset_len];
        if valid_onset(onset) {
            match_rhyme(chars, pos, onset, lead, c_start + onset_len, limit, strict, &mut out);
        }
    }
    out
}

pub fn parse_chart(chars: &[char], limit: usize, is_stepping: bool, strict: bool) -> Vec<Vec<Edge>> {
    let mut valid_at: Vec<Vec<Edge>> = (0..limit).map(|p| match_syllables_at(chars, p, limit, strict)).collect();
    let mut best_cover = vec![0usize; limit + 1];
    for p in (0..limit).rev() {
        best_cover[p] = if !is_lao_char(chars[p]) { 1 + best_cover[p + 1] }
            else { valid_at[p].iter().map(|e| (e.end - p) + best_cover[e.end]).max().unwrap_or(best_cover[p + 1]) };
    }
    let mut chart: Vec<Vec<Edge>> = vec![Vec::new(); limit];
    let mut p = 0;
    while p < limit {
        if !is_lao_char(chars[p]) {
            let mut end = p + 1;
            while end < limit && !is_lao_char(chars[end]) { end += 1; }
            chart[p].push(Edge { start: p, end, kind: EdgeKind::NonLao(chars[p..end].iter().collect()) });
            p = end;
            continue;
        }
        let good: Vec<Edge> = valid_at[p].drain(..).filter(|e| (e.end - p) + best_cover[e.end] == best_cover[p]).collect();
        if !good.is_empty() {
            chart[p] = good;
            p += 1;
        } else {
            let mut end = p + 1;
            while end < limit && is_lao_char(chars[end]) && valid_at[end].is_empty() && !is_strict_initial(chars, end) {
                if chars[end - 1] == 'ະ' { break; }
                end += 1;
            }
            let text: String = chars[p..end].iter().collect();
            if is_stepping && end == limit && !match_syllables_at(chars, p, chars.len(), strict).is_empty() {
                let c_idx = if is_leading_vowel(chars[p]) { p + 1 } else { p };
                let cls = if c_idx < limit {
                    match single_class(chars[c_idx]) { Some(Class::High) => "H", Some(Class::Mid) => "M", Some(Class::Low) => "L", None => "?" }
                } else { "lead" };
                chart[p].push(Edge { start: p, end, kind: EdgeKind::InProgress { text, class_hint: cls.into() } });
            } else {
                let partial = match_syllables_at(chars, p, end, strict).first().and_then(|e| match &e.kind { EdgeKind::Valid(s) => Some(s.text.clone()), _ => None });
                chart[p].push(Edge { start: p, end, kind: EdgeKind::BrokenLao { text, failed_after: partial } });
            }
            p = end;
        }
    }
    chart
}
