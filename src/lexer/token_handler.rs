use crate::lexer::tokens::{Token, Type};
use crate::types::{is_boolean, is_float, is_number, is_string};

pub fn generate_token_from_word(word: &str) -> Token {
    let cleaned = word.trim().trim_end_matches(';');

    if let Some(t) = builtin_type(cleaned) {
        return Token::Type(t);
    }

    if is_string(cleaned) {
        // Trimming the quotations from the string
        let first_char = cleaned.chars().next().unwrap();
        return Token::String(cleaned.trim_end_matches(first_char).trim_start_matches(first_char).to_string());
    }

    if is_boolean(cleaned) {
        return Token::Bool(cleaned == "true");
    }
    
    if is_number(cleaned) {
        return Token::Int(cleaned.parse().unwrap());
    }

    if is_float(cleaned) {
        return Token::Float(cleaned.parse().unwrap());
    }

    Token::Identifier(cleaned.to_string())
}

pub fn generate_token_from_char(c: char) -> Option<Token> {
    match c {
        ':' => Some(Token::Colon),
        '=' => Some(Token::Equal),
        ';' => Some(Token::Semicolon),
        ',' => Some(Token::Comma),
        '(' => Some(Token::LeftParenthesis),
        ')' => Some(Token::RightParenthesis),
        _ => None,
    }
}

fn builtin_type(word: &str) -> Option<Type> {
    Some(match word {
        "int" => Type::Int,
        "bool" => Type::Bool,
        "float" => Type::Float,
        "str" => Type::Str,
        _ => return None,
    })
}
