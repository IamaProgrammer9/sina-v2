use crate::lexer;
use crate::lexer::tokens::{Token, Type};
use crate::parser::expressions::Value;
use crate::parser::expressions::ValueType;

/// Takes a value as a Token and turns it into a [Token::Type].
/// # Arguments
/// `token`: the Token to turn into a [Token::Type].
/// # Returns
/// a Token representing a [Token::Type]
/// # Usage
/// Only made for lexer, must not be used for parser/evaluator.
pub fn get_type_from_value_token(value_token: &Token) -> Token {
    match value_token {
        Token::Int(_) => Token::Type(Type::Int),
        Token::String(_) => Token::Type(Type::Str),
        Token::Bool(_) => Token::Type(Type::Bool),
        Token::Float(_) => Token::Type(Type::Float),
        Token::Null => Token::Type(Type::Null),
        _ => Token::Type(Type::Unknown),
    }
}

/// Takes a [Token] and turns it into a [Value].
/// # Arguments
/// `token`: the Token to turn into a Value.
/// # Returns
/// [Value]
/// # Panics
/// if the Token type does not match a Value type.
pub fn token_to_value(token: &Token) -> Value {
    match token {
        Token::Int(s) => Value::Int(*s),
        Token::String(s) => Value::Str(s.to_string()),
        Token::Bool(s) => Value::Bool(*s),
        Token::Float(f) => Value::Float(*f),
        Token::Identifier(s) => Value::ProgramObject(vec![token.clone()]),
        Token::Null => Value::Null,
        _=> {
            eprintln!("Invalid attempt to turn token {:?} into a value", token);
            std::process::exit(1);
        }
    }
}

/// Takes a [Token] and turns it into a [ValueType].
/// # Arguments
/// `token`: the Token to turn into a Type.
/// # Returns
/// [ValueType]
/// # Panics
/// if the Token type does not have a corresponding Type.
/// # Usage
/// Mainly used by the parser to create declaration statements. 
pub fn token_to_type(token: &Token) -> ValueType {
    match token {
        Token::Type(Type::Int) => ValueType::Int,
        Token::Type(Type::Str) => ValueType::Str,
        Token::Type(Type::Bool) => ValueType::Bool,
        Token::Type(Type::Float) => ValueType::Float,
        Token::Type(Type::Null) => ValueType::Null,
        Token::Identifier(s) => ValueType::ProgramObject(s.clone()),
        _=> {
            eprintln!("Invalid attempt to turn token {:?} into a type", token);
            std::process::exit(1);
        }
    }    
}
