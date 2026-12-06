use crate::audio::types::AudioState;
use crate::wake_word::wake_word::normalize_text;
use log::{trace, warn};
use strsim::levenshtein;
use tauri::AppHandle;

pub(super) fn strip_and_record(app: &AppHandle, state: &AudioState, text: String) -> String {
    match state.strip_word.lock().take() {
        Some(word) => {
            let stripped = strip_trailing_wake_word(&text, &word);
            if stripped != text {
                if let Err(e) = crate::history::update_last_transcription(app, stripped.clone()) {
                    warn!("Failed to update history after wake word strip: {}", e);
                }
            }
            stripped
        }
        None => text,
    }
}

pub(crate) fn has_speech(text: &str) -> bool {
    text.chars().any(char::is_alphanumeric)
}

fn strip_trailing_wake_word(text: &str, wake_word: &str) -> String {
    let ww = wake_word.trim();
    if ww.is_empty() {
        return text.to_string();
    }

    let trimmed = text.trim();
    let text_words: Vec<&str> = trimmed.split_whitespace().collect();

    let ww_normalized = normalize_text(ww);
    let ww_words: Vec<&str> = ww_normalized.split_whitespace().collect();

    if text_words.len() < ww_words.len() {
        return trimmed.to_string();
    }

    // Search within the last words with a margin of 2 for trailing noise from STT
    let margin = 2;
    let earliest_start = text_words.len().saturating_sub(ww_words.len() + margin);

    for start in earliest_start..=(text_words.len() - ww_words.len()) {
        let candidate = &text_words[start..start + ww_words.len()];

        let all_match = candidate.iter().zip(ww_words.iter()).all(|(tw, ww_w)| {
            let tw_norm = normalize_text(tw);
            let max_distance = if ww_w.len() <= 3 { 1 } else { 2 };
            levenshtein(&tw_norm, ww_w) <= max_distance
        });

        if all_match {
            let result = text_words[..start].join(" ");
            trace!(
                "Stripped trailing wake word \"{}\" from transcription",
                wake_word
            );
            return result;
        }
    }

    trimmed.to_string()
}

static FILLER_WORDS: &[&str] = &[
    "euh", "hmm", "hm", "mmm", "uh", "um", "uhm", "umm", "uhh", "uhhh", "ah", "mm", "mh", "eh",
    "ehh", "ha", "mm-hmm",
];

fn is_filler(word: &str) -> bool {
    let normalized = word.trim_matches(|c: char| !c.is_alphanumeric());
    if normalized.is_empty() {
        return false;
    }
    let lower = normalized.to_lowercase();
    FILLER_WORDS.contains(&lower.as_str())
}

pub(super) fn clean_transcription(text: &str, remove_hesitations: bool) -> String {
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|w| !remove_hesitations || !is_filler(w))
        .collect();
    if words.is_empty() {
        return String::new();
    }

    let mut result: Vec<&str> = Vec::with_capacity(words.len());
    let mut i = 0;

    while i < words.len() {
        let current_lower = words[i].to_lowercase();
        let mut count = 1;

        while i + count < words.len() && words[i + count].to_lowercase() == current_lower {
            count += 1;
        }

        if count >= 3 {
            result.push(words[i]);
            result.push(words[i + 1]);
        } else {
            for j in 0..count {
                result.push(words[i + j]);
            }
        }

        i += count;
    }

    result.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn punctuation_only_text_has_no_speech() {
        for text in [".", " ? ", "…", "", "   "] {
            assert!(!has_speech(text), "{:?}", text);
        }
    }

    #[test]
    fn text_with_a_letter_or_digit_has_speech() {
        for text in ["42", "é", "ok."] {
            assert!(has_speech(text), "{:?}", text);
        }
    }

    #[test]
    fn strip_exact_match_single_word() {
        assert_eq!(
            strip_trailing_wake_word("bonjour validate", "validate"),
            "bonjour"
        );
    }

    #[test]
    fn strip_exact_match_multi_word() {
        assert_eq!(
            strip_trailing_wake_word("bonjour le monde alix validate", "alix validate"),
            "bonjour le monde"
        );
    }

    #[test]
    fn strip_fuzzy_match_accent() {
        // STT transcribes "validé" instead of "validate" — Levenshtein ≤ 2
        assert_eq!(
            strip_trailing_wake_word("bonjour alix validé", "alix validate"),
            "bonjour"
        );
    }

    #[test]
    fn strip_fuzzy_match_typo() {
        // STT transcribes "validatte" — Levenshtein ≤ 2
        assert_eq!(
            strip_trailing_wake_word("bonjour alix validatte", "alix validate"),
            "bonjour"
        );
    }

    #[test]
    fn strip_fuzzy_match_missing_char() {
        // STT transcribes "validat" — Levenshtein = 1
        assert_eq!(
            strip_trailing_wake_word("bonjour alix validat", "alix validate"),
            "bonjour"
        );
    }

    #[test]
    fn strip_with_trailing_noise() {
        // Trailing noise word after wake word — margin handles it
        assert_eq!(
            strip_trailing_wake_word("bonjour alix validate ok", "alix validate"),
            "bonjour"
        );
    }

    #[test]
    fn strip_case_insensitive() {
        assert_eq!(
            strip_trailing_wake_word("bonjour Alix Validate", "alix validate"),
            "bonjour"
        );
    }

    #[test]
    fn strip_no_match_returns_original() {
        assert_eq!(
            strip_trailing_wake_word("bonjour le monde", "alix validate"),
            "bonjour le monde"
        );
    }

    #[test]
    fn strip_empty_wake_word() {
        assert_eq!(
            strip_trailing_wake_word("bonjour le monde", ""),
            "bonjour le monde"
        );
    }

    #[test]
    fn strip_text_shorter_than_wake_word() {
        assert_eq!(
            strip_trailing_wake_word("validate", "alix validate"),
            "validate"
        );
    }

    #[test]
    fn strip_only_wake_word() {
        assert_eq!(
            strip_trailing_wake_word("alix validate", "alix validate"),
            ""
        );
    }

    #[test]
    fn strip_with_punctuation_from_stt() {
        assert_eq!(
            strip_trailing_wake_word("bonjour alix validate.", "alix validate"),
            "bonjour"
        );
    }

    #[test]
    fn dedup_four_to_two() {
        assert_eq!(clean_transcription("je je je je vais", true), "je je vais");
    }

    #[test]
    fn dedup_two_kept_unchanged() {
        assert_eq!(clean_transcription("oui oui", true), "oui oui");
    }

    #[test]
    fn dedup_five_to_two() {
        assert_eq!(
            clean_transcription("the the the the the cat", true),
            "the the cat"
        );
    }

    #[test]
    fn dedup_three_to_two_case_insensitive() {
        assert_eq!(
            clean_transcription("Hello HELLO hello world", true),
            "Hello HELLO world"
        );
    }

    #[test]
    fn dedup_no_repetition() {
        assert_eq!(
            clean_transcription("normal sentence", true),
            "normal sentence"
        );
    }

    #[test]
    fn dedup_empty_string() {
        assert_eq!(clean_transcription("", true), "");
    }

    #[test]
    fn dedup_single_word() {
        assert_eq!(clean_transcription("word", true), "word");
    }

    #[test]
    fn dedup_multiple_groups() {
        assert_eq!(
            clean_transcription("the the the cat the the the dog", true),
            "the the cat the the dog"
        );
    }

    #[test]
    fn dedup_exactly_three_to_two() {
        assert_eq!(
            clean_transcription("hello hello hello world", true),
            "hello hello world"
        );
    }

    #[test]
    fn dedup_one_occurrence_unchanged() {
        assert_eq!(clean_transcription("hello world", true), "hello world");
    }

    #[test]
    fn filler_isolated_removed() {
        assert_eq!(clean_transcription("je euh vais", true), "je vais");
    }

    #[test]
    fn filler_repeated_fully_removed() {
        assert_eq!(clean_transcription("euh euh euh bonjour", true), "bonjour");
    }

    #[test]
    fn filler_substring_in_real_word_kept() {
        assert_eq!(
            clean_transcription("aujourd'hui ah hammer", true),
            "aujourd'hui hammer"
        );
    }

    #[test]
    fn filler_mm_hmm_removed() {
        assert_eq!(
            clean_transcription("oui mm-hmm bonjour", true),
            "oui bonjour"
        );
    }

    #[test]
    fn hesitations_kept_when_disabled() {
        assert_eq!(clean_transcription("je euh vais", false), "je euh vais");
    }

    #[test]
    fn hesitations_only_text_kept_when_disabled() {
        assert_eq!(clean_transcription("um", false), "um");
    }

    #[test]
    fn repeats_deduped_while_hesitations_kept() {
        assert_eq!(
            clean_transcription("euh euh euh bonjour bonjour bonjour", false),
            "euh euh bonjour bonjour"
        );
    }
}
