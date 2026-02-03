pub const BUILTIN_TYPES: &[&str] = &["int", "float", "str", "bool"];
pub const SEPARATORS: &[char] = &[':', '=', ',', '(', ')'];

pub fn is_number(word: &str) -> bool {
    word.parse::<i64>().is_ok()
}

pub fn is_float(word: &str) -> bool {
    word.parse::<f64>().is_ok()
}

pub fn is_boolean(word: &str) -> bool {
    word == "true" || word == "false"
}

pub fn is_string(word: &str) -> bool {
    if word.starts_with('\'') && word.ends_with('\'') {
        true
    } else if word.starts_with('"') && word.ends_with('"') {
        true
    } else {
        false
    }
}
