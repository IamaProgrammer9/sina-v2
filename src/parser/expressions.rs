use crate::lexer::tokens::Token;

/// Global enum for Sina Expressions
/// # Supported expression types
/// ## VariableDeclaration
/// Used for Expressions that create a new Variable.
/// ```
/// let x: str = 'Hello';
/// ```
#[derive(Debug, PartialEq, Clone)]
pub enum Expr {
    VariableDeclaration(VariableDeclaration),
}

#[derive(Debug, PartialEq, Clone)]
pub struct VariableDeclaration {
    pub is_constant: bool,
    pub name: String,
    pub expected_type: ValueType,
    pub value: Value,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Int(i64),
    Str(String),
    Float(f64),
    Bool(bool),
    ProgramObject(Vec<Token>),
    Null
}

impl Value {
    pub fn as_str(&self) -> String {
        match self {
            &Value::Str(ref s) => s.to_string(),
            &Value::Int(i) => i.to_string(),
            &Value::Float(f) => f.to_string(),
            &Value::Bool(b) => b.to_string(),
            &Value::ProgramObject(ref _tokens) => format!("{:?}", _tokens),
            &Value::Null => "null".to_string()
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum ValueType {
    Int,
    Float,
    Str,
    Bool,
    Null,
    ProgramObject(String),
}

impl ValueType {
    pub fn as_str(&self) -> &str {
        match self {
            ValueType::Str => "str",
            ValueType::Int => "int",
            ValueType::Float => "float",
            ValueType::Bool => "bool",
            ValueType::Null => "null",
            ValueType::ProgramObject(s) => s.as_str(),
        }
    }
}
