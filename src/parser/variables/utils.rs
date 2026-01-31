use crate::lexer::tokens::{Token, Type};

pub fn get_type_from_value_token(value_token: &Token) -> Token {
    match value_token {
        Token::Int(_) => Token::Type(Type::Int),
        Token::String(_) => Token::Type(Type::Str),
        Token::Bool(_) => Token::Type(Type::Bool),
        Token::Float(_) => Token::Type(Type::Float),
        _ => Token::Type(Type::Unknown),
    }
}