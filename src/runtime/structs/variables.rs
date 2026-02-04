/// The main struct for variables at runtime.
#[derive(Debug, PartialEq, Clone)]
pub struct Variable {
    pub value: RuntimeValue,
    pub is_constant: bool,
}

/// The main enum for values at runtime.
#[derive(Debug, PartialEq, Clone)]
pub enum RuntimeValue {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Null,
}

impl RuntimeValue {
    pub fn get_type(&self) -> ValueType {
        match self {
            RuntimeValue::Int(_) => ValueType::Int,
            RuntimeValue::Float(_) => ValueType::Float,
            RuntimeValue::Str(_) => ValueType::Str,
            RuntimeValue::Bool(_) => ValueType::Bool,
            RuntimeValue::Null => ValueType::Null,
        }
    }

    /// Get the &str of the value to print.
    pub fn as_string(&self) -> String {
        match self {
            RuntimeValue::Int(i) => i.to_string(),
            RuntimeValue::Float(f) => f.to_string(),
            RuntimeValue::Str(s) => s.clone(),
            RuntimeValue::Bool(b) => b.to_string(),
            RuntimeValue::Null => "null".to_string(),
        }
    }
}

pub enum ValueType {
    Int,
    Float,
    Str,
    Bool,
    Null,
}
