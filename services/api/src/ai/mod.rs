pub mod gemini;
pub mod gemini_evidence;
pub mod laya;

/// Lower-cased alphanumeric word tokens of `text`.
pub(crate) fn word_tokens(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// True when any token starts with one of `stems` (so "leak" matches
/// "leaking"/"leakage"). Short stems (<= 3 chars, e.g. "ac") must match a
/// whole word, so "ac" never matches "back", "place" or "crack".
pub(crate) fn has_any_word(tokens: &[String], stems: &[&str]) -> bool {
    tokens.iter().any(|t| {
        stems.iter().any(|s| {
            if s.len() <= 3 {
                t == s
            } else {
                t.starts_with(s)
            }
        })
    })
}
