use crate::lexer::tokens::Token;

pub mod tokens;
mod variables;
pub mod utils;
mod token_handler;

pub fn lex_file(file_content: Vec<String>) {
    for (i, c) in file_content.iter().enumerate() {
        lex_line(c);
    }
}

pub fn lex_line(line: &str) -> Vec<Token> {
    let trimmed_line = line.trim_start().trim_end();
    let mut tokens: Vec<Token> = Vec::new();
    // Indicates the last index of an expression separator (keywords, columns, brackets)
    let mut last_separator_index: usize = 0;

    // Skip empty lines for efficiency
    if trimmed_line.is_empty() {
        return tokens;
    }
    // Let/Const tokens
    if trimmed_line.starts_with("let") {
        tokens.push(Token::Let);
        last_separator_index = 3;
    }
    if trimmed_line.starts_with("const") {
        tokens.push(Token::Const);
        last_separator_index = 5;
    }
    for (i, c) in trimmed_line.char_indices() {
        if c == ':' || c == '=' {
            let word: String = trimmed_line[last_separator_index..i].to_string();
            last_separator_index = i + 1;
            println!("Detected word {}", word);
        }
    }
    tokens
}
