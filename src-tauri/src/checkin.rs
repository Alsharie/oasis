//! Daily eye check-in: symptom lists and the warning-sign rule.

/// Any of these means: see a doctor today. Nothing else is advised.
pub const WARNING_SIGNS: [&str; 5] = ["vision-loss", "flashes", "floaters", "eye-pain", "double-vision"];
pub const SYMPTOMS: [&str; 5] = ["tired", "dry", "burning", "blurry", "headache"];

pub fn has_red_flag(symptoms: &[String]) -> bool {
    symptoms.iter().any(|s| WARNING_SIGNS.contains(&s.as_str()))
}

/// Clamp the score to 1–5 and keep only known symptom ids, once each, in order.
pub fn clean(score: u8, symptoms: &[String]) -> (u8, Vec<String>) {
    let mut out: Vec<String> = Vec::new();
    for s in symptoms {
        let known = WARNING_SIGNS.contains(&s.as_str()) || SYMPTOMS.contains(&s.as_str());
        if known && !out.contains(s) {
            out.push(s.clone());
        }
    }
    (score.clamp(1, 5), out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn red_flag_detected_for_any_warning_sign() {
        for w in WARNING_SIGNS {
            assert!(has_red_flag(&v(&["tired", w])), "{w}");
        }
        assert!(!has_red_flag(&v(&SYMPTOMS)));
        assert!(!has_red_flag(&[]));
    }

    #[test]
    fn unknown_symptoms_dropped_and_score_clamped() {
        assert_eq!(clean(0, &v(&["dry", "made-up", "flashes", "dry"])), (1, v(&["dry", "flashes"])));
        assert_eq!(clean(9, &[]), (5, vec![]));
    }
}
