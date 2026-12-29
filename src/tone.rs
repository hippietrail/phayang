#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class { High, Mid, Low }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ending { Live, DeadShort, DeadLong }

#[derive(Clone, Debug)]
pub struct RuleStep {
    pub rule: &'static str,
    pub detail: String,
    pub state: String,
}

#[derive(Clone, Debug)]
pub struct Syllable {
    pub text: String,
    pub onset_note: &'static str,
    pub class: Class,
    pub vowel_note: &'static str,
    pub ending: Ending,
    pub tone_mark: Option<char>,
    pub tone_name: &'static str,
    pub pitch: &'static str,
    pub steps: Vec<RuleStep>,
}

pub fn single_class(c: char) -> Option<Class> {
    match c {
        'ຂ' | 'ສ' | 'ຖ' | 'ຜ' | 'ຝ' | 'ຫ' => Some(Class::High),
        'ກ' | 'ຈ' | 'ດ' | 'ຕ' | 'ບ' | 'ປ' | 'ຢ' | 'ອ' => Some(Class::Mid),
        'ຄ' | 'ງ' | 'ຊ' | 'ຍ' | 'ທ' | 'ນ' | 'ພ' | 'ຟ' | 'ມ' | 'ຣ' | 'ລ' | 'ວ' | 'ຮ' => Some(Class::Low),
        'ໜ' | 'ໝ' => Some(Class::High), // Atomic ligatures: always High
        _ => None,
    }
}

pub fn is_sonorant_low(c: char) -> bool {
    matches!(c, 'ງ' | 'ຍ' | 'ນ' | 'ມ' | 'ຣ' | 'ລ' | 'ວ')
}

pub fn derive_tone(
    text: String,
    onset: &[char],
    vowel_note: &'static str,
    is_short: bool,
    force_live: bool,
    coda: Option<char>,
    tone_mark: Option<char>,
) -> Syllable {
    let mut steps = Vec::new();

    // Rule 1: Onset & Class (preserving ຫມ vs ໝ distinction)
    let (class, onset_note) = if onset.len() == 2 && onset[0] == 'ຫ' && is_sonorant_low(onset[1]) {
        (Class::High, "ຫ-digraph promotes Low sonorant → High")
    } else if onset.len() == 2 {
        let c = single_class(onset[0]).unwrap_or(Class::Low);
        (c, "Cluster inherits first consonant class")
    } else {
        let c = single_class(onset[0]).unwrap_or(Class::Low);
        let note = match onset[0] {
            'ໜ' | 'ໝ' => "Atomic ligature (unambiguous High)",
            _ => "Single initial consonant",
        };
        (c, note)
    };
    steps.push(RuleStep {
        rule: "1. Onset Class",
        detail: format!("{} ({})", onset.iter().collect::<String>(), onset_note),
        state: format!("{:?}", class),
    });

    // Rule 2: Vowel Length & Special Nasal
    steps.push(RuleStep {
        rule: "2. Vowel Nucleus",
        detail: vowel_note.to_string(),
        state: if is_short { "Short".into() } else { "Long".into() },
    });

    // Rule 3: Live vs Dead Ending
    let ending = if force_live {
        Ending::Live
    } else if let Some(f) = coda {
        match f {
            'ກ' | 'ດ' | 'ບ' => if is_short { Ending::DeadShort } else { Ending::DeadLong },
            _ => Ending::Live,
        }
    } else if is_short {
        Ending::DeadShort
    } else {
        Ending::Live
    };
    steps.push(RuleStep {
        rule: "3. Live / Dead",
        detail: match coda {
            Some(f) => format!("Final '{}' → {:?}", f, ending),
            None => format!("Open syllable → {:?}", ending),
        },
        state: format!("{:?}", ending),
    });

    // Rule 4: Tone Mark or Unmarked Matrix (Vientiane Standard)
    let (tone_name, pitch, rule_detail) = match tone_mark {
        Some('່') => ("Mid", "˧", "Mai Ek (່) → Mid across all classes"),
        Some('້') => match class {
            Class::High => ("Low", "˨˩", "Mai Tho (້) + High → Low"),
            Class::Mid | Class::Low => ("High-Falling", "˥˧", "Mai Tho (້) + Mid/Low → High-Falling"),
        },
        Some('໊') => ("High", "˦", "Mai Ti (໊) → High"),
        Some('໋') => ("Rising", "˨˦", "Mai Chattawa (໋) → Rising"),
        _ => match (class, ending) {
            (Class::High, Ending::Live) => ("Rising", "˨˦", "Unmarked High + Live → Rising"),
            (Class::Mid, Ending::Live) => ("Low-Rising", "˩˧", "Unmarked Mid + Live → Low-Rising"),
            (Class::Low, Ending::Live) => ("High", "˦", "Unmarked Low + Live → High"),
            (Class::High | Class::Mid, Ending::DeadShort) => ("High", "˦", "Unmarked High/Mid + Dead-Short → High"),
            (Class::Low, Ending::DeadShort) => ("Mid", "˧", "Unmarked Low + Dead-Short → Mid"),
            (Class::High | Class::Mid, Ending::DeadLong) => ("Low", "˨˩", "Unmarked High/Mid + Dead-Long → Low"),
            (Class::Low, Ending::DeadLong) => ("High-Falling", "˥˧", "Unmarked Low + Dead-Long → High-Falling"),
        },
    };
    steps.push(RuleStep {
        rule: "4. Tone Matrix",
        detail: rule_detail.to_string(),
        state: format!("{} {}", tone_name, pitch),
    });

    Syllable { text, onset_note, class, vowel_note, ending, tone_mark, tone_name, pitch, steps }
}
