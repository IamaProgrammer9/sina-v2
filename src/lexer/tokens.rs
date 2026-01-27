/// The main Token enum for the Lexer.
/// # Values
/// `Let`: a let keyword at the start of a variable declaration statement.
/// `Const`: a const keyword at the start of a variable declaration statement.
/// `Identifier`: the name of the variable in a variable declaration statement.
/// `IdentifierType`: the developer specified type in a variable declaration statement.
/// `Colon`: a regular colon (:).
/// `Equal`: an Equal sign (=).
/// `Semicolon`: a semicolon (;).
/// `Value`: String of an attempt to copy a value, whether it's a variable's name.
pub enum Token {
    Let,
    Const,
    Identifier(String),
    IdentifierType(IdentifierType),
    Colon,
    Equal,
    Semicolon,
    Value(String),
}

pub enum IdentifierType {
    Int,
    Str,
    Float,
    Bool,
}
