use crate::parser::{is_final_cons, is_tone, Edge, EdgeKind};
use crate::tone::{derive_tone, single_class};

pub fn scan_marks(chars: &[char], mut i: usize, limit: usize, strict: bool, ul: &mut Option<char>, tone: &mut Option<char>, nik: &mut bool) -> usize {
    while i < limit {
        match chars[i] {
            'ິ' | 'ີ' | 'ຶ' | 'ື' | 'ຸ' | 'ູ' | 'ົ' | 'ັ' if ul.is_none() => {
                if strict && (tone.is_some() || *nik) { break; }
                *ul = Some(chars[i]); i += 1;
            }
            'ໍ' if !*nik => {
                if strict && tone.is_some() { break; }
                *nik = true; i += 1;
            }
            c if is_tone(c) && tone.is_none() => { *tone = Some(c); i += 1; }
            _ => break,
        }
    }
    i
}

pub fn match_rhyme(chars: &[char], pos: usize, onset: &[char], lead: Option<char>, c_end: usize, limit: usize, strict: bool, out: &mut Vec<Edge>) {
    let mut ul = None;
    let mut tone = None;
    let mut nik = false;
    let i = scan_marks(chars, c_end, limit, strict, &mut ul, &mut tone, &mut nik);

    let mut push = |mut end: usize, v_note: &'static str, short: bool, live: bool, coda: Option<char>, t: Option<char>| {
        if end <= limit {
            // Absorb trailing silenced consonant + karan (e.g. ລິງກ໌)
            if end + 1 < limit && single_class(chars[end]).is_some() && chars[end + 1] == '໌' {
                end += 2;
            }
            let text: String = chars[pos..end].iter().collect();
            let syl = derive_tone(text, onset, v_note, short, live, coda, t);
            out.push(Edge { start: pos, end, kind: EdgeKind::Valid(syl) });
        }
    };

    if let Some(lv) = lead {
        if ul.is_none() && !nik {
            if i < limit && chars[i] == 'ະ' {
                push(i + 1, "Leading + -ະ (Short)", true, false, None, tone);
            } else if lv == 'ເ' && i < limit && chars[i] == 'າ' {
                let mut t2 = tone;
                let j = if strict { i + 1 } else { scan_marks(chars, i + 1, limit, false, &mut ul, &mut t2, &mut nik) };
                let note = if tone.is_none() && t2.is_some() { "ເ-າ (⚠️ tone after າ)" } else { "ເ-າ (Diphthong /aw/)" };
                if j < limit && chars[j] == 'ະ' { push(j + 1, "ເ-າະ (Short /ɔ/)", true, false, None, t2); }
                else { push(j, note, true, true, None, t2); }
            } else {
                push(i, "Open Leading Vowel", false, matches!(lv, 'ໃ' | 'ໄ'), None, tone);
                if !matches!(lv, 'ໃ' | 'ໄ') && i < limit && is_final_cons(chars[i]) {
                    push(i + 1, "Leading Vowel + Coda", false, false, Some(chars[i]), tone);
                }
            }
        } else if ul == Some('ັ') && matches!(lv, 'ເ' | 'ແ') && i < limit && is_final_cons(chars[i]) {
            push(i + 1, "ເ-ັ / ແ-ັ + Coda (Short)", true, false, Some(chars[i]), tone);
        } else if ul == Some('ິ') && lv == 'ເ' {
            push(i, "ເ-ິ (Open Short /ə/)", true, false, None, tone);
            if i < limit && is_final_cons(chars[i]) { push(i + 1, "ເ-ິ + Coda (Short /ə/)", true, false, Some(chars[i]), tone); }
        } else if ul == Some('ີ') && lv == 'ເ' {
            push(i, "ເ-ີ (Open Long /əə/)", false, true, None, tone);
            if i < limit && is_final_cons(chars[i]) { push(i + 1, "ເ-ີ + Coda (Long /əə/)", false, false, Some(chars[i]), tone); }
        } else if ul == Some('ື') && lv == 'ເ' && i < limit && chars[i] == 'ອ' {
            push(i + 1, "ເ-ືອ (Open Long /ʉa/)", false, true, None, tone);
            if i + 1 < limit && is_final_cons(chars[i + 1]) { push(i + 2, "ເ-ືອ + Coda (Long /ʉa/)", false, false, Some(chars[i + 1]), tone); }
        } else if ul == Some('ົ') && lv == 'ເ' && i < limit && chars[i] == 'າ' {
            push(i + 1, "ເ-ົາ (Short /aw/)", true, true, None, tone);
        } else if ul == Some('ັ') && lv == 'ເ' && i < limit && chars[i] == 'ຍ' {
            push(i + 1, "ເ-ັຍ (Short /ia/)", true, true, None, tone);
        }
        return;
    }

    if ul.is_none() {
        if i < limit && chars[i] == 'ຳ' && !nik {
            let mut t2 = tone;
            let j = if strict { i + 1 } else { scan_marks(chars, i + 1, limit, false, &mut ul, &mut t2, &mut nik) };
            push(j, "-ຳ Sara Am (Short+Live)", true, true, None, t2);
            return;
        } else if !strict && nik && i < limit && chars[i] == 'າ' {
            let mut t2 = tone;
            let j = scan_marks(chars, i + 1, limit, false, &mut ul, &mut t2, &mut nik);
            push(j, "-ໍ+າ Sara Am (⚠️ decomposed)", true, true, None, t2);
            return;
        } else if !strict && !nik && i + 1 < limit && chars[i] == 'າ' && chars[i + 1] == 'ໍ' {
            push(i + 2, "-າ+ໍ Sara Am (⚠️ reversed)", true, true, None, tone);
            return;
        } else if nik {
            push(i, "-ໍ Open Short /ɔ/", true, false, None, tone);
            if i < limit && is_final_cons(chars[i]) { push(i + 1, "-ໍ + Coda (Short /ɔ/)", true, false, Some(chars[i]), tone); }
            return;
        }
    }

    if i < limit && chars[i] == 'ະ' && ul.is_none() {
        push(i + 1, "-ະ (Open Short /a/)", true, false, None, tone);
    } else if i < limit && chars[i] == 'າ' && ul.is_none() {
        let mut t2 = tone;
        let j = if strict { i + 1 } else { scan_marks(chars, i + 1, limit, false, &mut ul, &mut t2, &mut nik) };
        let warn = tone.is_none() && t2.is_some();
        push(j, if warn { "-າ (⚠️ tone after າ)" } else { "-າ (Long /aa/)" }, false, false, None, t2);
        if j < limit && is_final_cons(chars[j]) {
            push(j + 1, if warn { "-າ + Coda (⚠️ tone after າ)" } else { "-າ + Coda (Long)" }, false, false, Some(chars[j]), t2);
        }
    } else if ul == Some('ື') && i < limit && chars[i] == 'ອ' {
        push(i + 1, "-ືອ (Open Long /ʉa/)", false, true, None, tone);
        if i + 1 < limit && is_final_cons(chars[i + 1]) { push(i + 2, "-ືອ + Coda (Long /ʉa/)", false, false, Some(chars[i + 1]), tone); }
    } else if ul.is_none() && i + 1 < limit && chars[i] == 'ອ' && is_final_cons(chars[i + 1]) {
        push(i + 2, "-ອ- + Coda (Long /ɔɔ/)", false, false, Some(chars[i + 1]), tone);
    } else if ul.is_none() && i + 1 < limit && chars[i] == 'ຽ' && is_final_cons(chars[i + 1]) {
        push(i + 2, "-ຽ- + Coda (Long /ia/)", false, false, Some(chars[i + 1]), tone);
    } else if ul == Some('ົ') && i < limit && chars[i] == 'ວ' {
        let mut t2 = tone;
        let j = if strict { i + 1 } else { scan_marks(chars, i + 1, limit, false, &mut ul, &mut t2, &mut nik) };
        push(j, "-ົວ (Open Diphthong /ua/)", false, true, None, t2);
    } else if ul.is_none() && i + 1 < limit && chars[i] == 'ວ' && is_final_cons(chars[i + 1]) {
        push(i + 2, "-ວ- + Coda (Diphthong /ua/)", false, false, Some(chars[i + 1]), tone);
    } else if let Some(v) = ul {
        let short = matches!(v, 'ິ' | 'ຶ' | 'ຸ' | 'ົ' | 'ັ');
        if v != 'ົ' && v != 'ັ' { push(i, "Upper/Lower Vowel (Open)", short, false, None, tone); }
        if i < limit && is_final_cons(chars[i]) { push(i + 1, "Upper/Lower Vowel + Coda", short, false, Some(chars[i]), tone); }
    } else if i < limit && is_final_cons(chars[i]) {
        push(i + 1, "Inherent /o/ + Coda (Short)", true, false, Some(chars[i]), tone);
    }
}
