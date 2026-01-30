use crate::{lexer::tokens::Token, types::SEPARATORS};

pub mod tokens;
mod variables;
pub mod utils;
mod token_handler;

pub fn lex_file(file_content: Vec<String>) -> Vec<Vec<Token>> {
    let mut all_tokens: Vec<Vec<Token>> = Vec::new();

    for line in file_content.iter() {
        let line_tokens = lex_line(line);
        if !line_tokens.is_empty() {
            all_tokens.push(line_tokens);
        }
    }

    println!("All Tokens: {:#?}", all_tokens);

    all_tokens
}


pub fn lex_line(line: &str) -> Vec<Token> {
    let trimmed_line = line.trim();
    let mut tokens: Vec<Token> = Vec::new();
    let mut last_separator_index: usize = 0;

    if trimmed_line.is_empty() {
        return tokens;
    }

    // Handle let/const keywords first
    if trimmed_line.starts_with("let") {
        tokens.push(Token::Let);
        last_separator_index = 3; // Skip "let"
    } else if trimmed_line.starts_with("const") {
        tokens.push(Token::Const);
        last_separator_index = 5; // Skip "const"
    }

    for (i, c) in trimmed_line.char_indices() {
        if SEPARATORS.contains(&c) {
            // 1️⃣ Extract the word BEFORE the separator
            if last_separator_index != i {
                let word = trimmed_line[last_separator_index..i].to_string();
                if !word.is_empty() {
                    let word_token = token_handler::generate_token_from_word(&word);
                    tokens.push(word_token);
                }
            }

            // 2️⃣ Handle separator itself
            if let Some(sep_token) = token_handler::generate_token_from_char(c) {
                tokens.push(sep_token);
            } else {
                eprintln!("Warning: Unrecognized separator '{}'", c);
                std::process::exit(1);
            }

            // 3️⃣ Update last_separator_index AFTER processing both
            last_separator_index = i + 1;
        }
    }

    // Handle any remaining word after the last separator
    if last_separator_index < trimmed_line.len() {
        let word = trimmed_line[last_separator_index..].to_string();
        if !word.is_empty() {
            let word_token = token_handler::generate_token_from_word(&word);
            tokens.push(word_token);
        }
    }

    tokens
}
