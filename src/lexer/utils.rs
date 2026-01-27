
/// Gets the index of a specific char in a specific line disregarding strings.
pub fn get_char_index(line: &str, char: &str) -> Option<usize> {
    let mut in_str: bool = false;
    for (i, c) in line.char_indices() {
        if c == '\'' {
            in_str = !in_str;
        }
        if c.to_string() == char.to_string() && !in_str {
            return Some(i);
        }
    }
    None
}
