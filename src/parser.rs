use crate::tone::{derive_tone, is_sonorant_low, single_class, Syllable};

#[derive(Clone, Debug)]
pub enum EdgeKind {
    Valid(Syllable),
    BrokenLao { text: String, failed_after: Option<String> },
    NonLao(String),
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub start: usize,
    pub end: usize,
    pub kind: EdgeKind,
}

pub fn is_lao_char(c: char) -> bool {
    ('\u{0E80}'..='\u{0EFF}').contains(&c)
}

pub fn is_leading_vowel(c: char) -> bool {
    matches!(c, 'ເ' | 'ແ' | 'ໂ' | 'ໃ' | 'ໄ')
}

pub fn is_tone(c: char) -> bool {
    matches!(c, '່' | '້' | '໊' | '໋')
}

pub fn is_final_cons(c: char) -> bool {
    matches!(c, 'ກ' | 'ງ' | 'ດ' | 'ນ' | 'ບ' | 'ມ' | 'ຍ' | 'ວ')
}

fn valid_onset(chars: &[char]) -> bool {
    match chars.len() {
        1 => single_class(chars[0]).is_some(),
        2 => {
            (chars[0] == 'ຫ' && is_sonorant_low(chars[1]))
                || (matches!(chars[0], 'ກ' | 'ຂ' | 'ຄ' | 'ປ' | 'ຜ' | 'ພ' | 'ຕ')
                    && matches!(chars[1], 'ລ' | 'ວ' | 'ຣ'))
        }
        _ => false,
    }
}

/// Enumerate all valid syllables starting strictly at `pos` within `limit`.
pub fn match_syllables_at(chars: &[char], pos: usize, limit: usize) -> Vec<Edge> {
    let mut out = Vec::new();
    if pos >= limit || !is_lao_char(chars[pos]) { return out; }

    let has_lead = is_leading_vowel(chars[pos]);
    let lead = if has_lead { Some(chars[pos]) } else { None };
    let c_start = if has_lead { pos + 1 } else { pos };

    for onset_len in 1..=2 {
        if c_start + onset_len > limit { break; }
        let onset = &chars[c_start..c_start + onset_len];
        if !valid_onset(onset) { continue; }

        let mut i = c_start + onset_len;
        let mut upper_lower: Option<char> = None;
        let mut tone: Option<char> = None;
        let mut has_nikhahit = false;

        while i < limit {
            match chars[i] {
                'ິ' | 'ີ' | 'ຶ' | 'ື' | 'ຸ' | 'ູ' | 'ົ' | 'ັ' if upper_lower.is_none() => {
                    upper_lower = Some(chars[i]);
                    i += 1;
                }
                'ໍ' if !has_nikhahit => { has_nikhahit = true; i += 1; }
                c if is_tone(c) && tone.is_none() => { tone = Some(c); i += 1; }
                _ => break,
            }
        }

        let mut push_cand = |end: usize, v_note: &'static str, short: bool, live: bool, coda: Option<char>| {
            if end <= limit {
                let text: String = chars[pos..end].iter().collect();
                let syl = derive_tone(text, onset, v_note, short, live, coda, tone);
                out.push(Edge { start: pos, end, kind: EdgeKind::Valid(syl) });
            }
        };

        // Branch 1: Leading vowel patterns
        if let Some(lv) = lead {
            if upper_lower.is_none() && !has_nikhahit {
                if i < limit && chars[i] == 'ະ' {
                    push_cand(i + 1, "Leading + -ະ (Short)", true, false, None);
                } else if lv == 'ເ' && i < limit && chars[i] == 'າ' {
                    if i + 1 < limit && chars[i + 1] == 'ະ' {
                        push_cand(i + 2, "ເ-າະ (Short /ɔ/)", true, false, None);
                    } else {
                        push_cand(i + 1, "ເ-າ (Diphthong /aw/)", true, true, None);
                    }
                } else if lv == 'ເ' && i < limit && chars[i] == 'ີ' {
                    if i + 1 < limit && is_final_cons(chars[i + 1]) {
                        push_cand(i + 2, "ເ-ີ + Coda (Long)", false, false, Some(chars[i + 1]));
                    } else {
                        push_cand(i + 1, "ເ-ີ (Open Long)", false, false, None);
                    }
                } else {
                    push_cand(i, "Open Leading Vowel", false, matches!(lv, 'ໃ' | 'ໄ'), None);
                    if i < limit && is_final_cons(chars[i]) {
                        push_cand(i + 1, "Leading Vowel + Coda", false, false, Some(chars[i]));
                    }
                }
            } else if upper_lower == Some('ົ') && lv == 'ເ' && i < limit && chars[i] == 'າ' {
                push_cand(i + 1, "ເ-ົາ (Short /aw/)", true, true, None);
            } else if upper_lower == Some('ັ') && lv == 'ເ' && i < limit && chars[i] == 'ຍ' {
                push_cand(i + 1, "ເ-ັຍ (Short /ia/)", true, true, None);
            }
            continue;
        }

        // Branch 2: All 3 ways of typing Sara Am (ຳ | ໍ+າ | າ+ໍ)
        if upper_lower.is_none() {
            if i < limit && chars[i] == 'ຳ' && !has_nikhahit {
                push_cand(i + 1, "-ຳ Sara Am (precomposed, Short+Live)", true, true, None);
                continue;
            } else if has_nikhahit && i < limit && chars[i] == 'າ' {
                push_cand(i + 1, "-ໍ+າ Sara Am (decomposed, Short+Live)", true, true, None);
                continue;
            } else if !has_nikhahit && i + 1 < limit && chars[i] == 'າ' && chars[i + 1] == 'ໍ' {
                push_cand(i + 2, "-າ+ໍ Sara Am (reversed decomposed, Short+Live)", true, true, None);
                continue;
            } else if has_nikhahit {
                push_cand(i, "-ໍ Open Short /ɔ/", true, false, None);
                if i < limit && is_final_cons(chars[i]) {
                    push_cand(i + 1, "-ໍ + Coda (Short)", true, false, Some(chars[i]));
                }
                continue;
            }
        }

        if i < limit && chars[i] == 'ະ' && upper_lower.is_none() {
            push_cand(i + 1, "-ະ (Open Short /a/)", true, false, None);
        } else if i < limit && chars[i] == 'າ' && upper_lower.is_none() {
            push_cand(i + 1, "-າ (Long /aa/)", false, false, None);
            if i + 1 < limit && is_final_cons(chars[i + 1]) {
                push_cand(i + 2, "-າ + Coda (Long)", false, false, Some(chars[i + 1]));
            }
        } else if let Some(v) = upper_lower {
            let short = matches!(v, 'ິ' | 'ຶ' | 'ຸ' | 'ົ' | 'ັ');
            if v != 'ົ' && v != 'ັ' {
                push_cand(i, "Upper/Lower Vowel (Open)", short, false, None);
            }
            if i < limit && is_final_cons(chars[i]) {
                push_cand(i + 1, "Upper/Lower Vowel + Coda", short, false, Some(chars[i]));
            }
        } else if i < limit && is_final_cons(chars[i]) {
            push_cand(i + 1, "Inherent /o/ + Coda (Short)", true, false, Some(chars[i]));
        }
    }
    out
}

/// Build DAG over `0..limit`, isolating Non-Lao runs, Broken Lao runs, and Valid syllables.
pub fn parse_chart(chars: &[char], limit: usize) -> Vec<Vec<Edge>> {
    let mut valid_at: Vec<Vec<Edge>> = (0..limit).map(|p| match_syllables_at(chars, p, limit)).collect();
    let mut can_reach = vec![false; limit + 1];
    can_reach[limit] = true;

    for p in (0..limit).rev() {
        if !is_lao_char(chars[p]) || valid_at[p].iter().any(|e| can_reach[e.end]) {
            can_reach[p] = true;
        }
    }

    let mut chart: Vec<Vec<Edge>> = vec![Vec::new(); limit];
    let mut p = 0;
    while p < limit {
        if !is_lao_char(chars[p]) {
            let mut end = p + 1;
            while end < limit && !is_lao_char(chars[end]) { end += 1; }
            let text: String = chars[p..end].iter().collect();
            chart[p].push(Edge { start: p, end, kind: EdgeKind::NonLao(text) });
            p = end;
            continue;
        }

        let good: Vec<Edge> = valid_at[p].drain(..).filter(|e| can_reach[e.end]).collect();
        if !good.is_empty() {
            chart[p] = good;
            p += 1;
        } else {
            let mut end = p + 1;
            while end < limit && is_lao_char(chars[end]) && !can_reach[end] && !is_leading_vowel(chars[end]) {
                if chars[end - 1] == 'ະ' { break; }
                end += 1;
            }
            let text: String = chars[p..end].iter().collect();
            let partial = match_syllables_at(chars, p, end).first().and_then(|e| match &e.kind {
                EdgeKind::Valid(s) => Some(s.text.clone()),
                _ => None,
            });
            chart[p].push(Edge { start: p, end, kind: EdgeKind::BrokenLao { text, failed_after: partial } });
            p = end;
        }
    }
    chart
}

