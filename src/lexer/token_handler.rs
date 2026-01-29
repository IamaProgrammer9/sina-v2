use crate::lexer::tokens::{Token, Type};
use crate::lexer::tokens::Type::Int;
use crate::types::{is_string, BUILTIN_TYPES};

pub fn generate_token_from_word(word: &str) -> Token {
    let cleaned_word = word.trim_start().trim_end().trim_end_matches(";");
    if BUILTIN_TYPES.contains(&cleaned_word) {
        let _type = match word {
            "int" => Type::Int,
            "bool" => Type::Bool,
            "float" => Type::Float,
            "str" => Type::Str,
            _ => Type::Unknown,
        };
        return Token::Type(_type);
    };
    if is_string(cleaned_word) {
        
    }
    todo!()
}
