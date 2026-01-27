use crate::lexer::tokens::Token;

pub mod tokens;
mod variables;
pub mod utils;

pub fn lex_line(line: &str) -> Vec<Token> {
    let trimmed_line = line.trim_start().trim_end();
    let mut tokens: Vec<Token> = Vec::new();

    if trimmed_line.is_empty() {
        return tokens;
    } else if trimmed_line.starts_with("#") {
        return tokens;
    } else if trimmed_line.starts_with("let") || trimmed_line.starts_with("const") {

    }
    todo!()
}