/// The main Token enum for the Lexer.
/// # Values
/// `Let`: a let keyword at the start of a variable declaration statement.
/// `Const`: a const keyword at the start of a variable declaration statement.
/// `Identifier`: the name of the variable in a variable declaration statement.
/// `Type`: represents a developer specified type (int, str, float, ...).
/// `Colon`: a regular colon (:).
/// `Equal`: an Equal sign (=).
/// `Semicolon`: a semicolon (;).
/// `Value`: String of an attempt to copy a value, whether it's a variable's name.
#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Let,
    Const,
    Identifier(String),
    Type(Type),
    Colon,
    Equal,
    Semicolon,
    Comma,
    LeftParenthesis,
    RightParenthesis,
    Value(String),
    String(String),
    Int(i64),
    Bool(bool),
    Float(f64),
    Null,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Type {
    Int,
    Str,
    Float,
    Bool,
    Unknown,
    Null,
    ProgramObject(String),
}
