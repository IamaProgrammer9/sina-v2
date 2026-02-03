use crate::lexer::tokens::Token;
use crate::runtime::structs::variables::RuntimeValue;
use crate::tree_objects::Function;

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
    FunctionCall(FunctionCall),
}

#[derive(Debug, PartialEq, Clone)]
pub struct VariableDeclaration {
    pub is_constant: bool,
    pub name: String,
    pub expected_type: ValueType,
    pub value: Value,
}

#[derive(Debug, PartialEq, Clone)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: Vec<Value>,
}

/// Main enum for values in the Parser.
/// # Difference between [RuntimeValue].
/// This enum contains parser-only values necessary for the parser, including `ProgramObject`
/// and `FunctionCall`, contradictory to the [RuntimeValue] which contains only valid runtime values,
/// limited to `Bool`, `Str`, ...etc.
#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Int(i64),
    Str(String),
    Float(f64),
    Bool(bool),
    ProgramObject(Vec<Token>),
    // FunctionCall(FunctionCall),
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
            // &Value::FunctionCall(ref func_call) => format!("{:?}", func_call.arguments),
            &Value::Null => "null".to_string(),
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
