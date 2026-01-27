use crate::parser::expressions::Value;

pub fn get_value_ast_from_string(value: &str) -> Value {
    return if value.starts_with('\'') || value.starts_with("'\\'") {
        Value::Str(value.to_string())
    } else if value.chars().next().unwrap().is_numeric() {
        if value.contains(".") {
            return Value::Float(value.parse::<f64>().unwrap());
        };
        Value::Int(value.parse::<usize>().unwrap())
    } else if value == "true" || value == "false" {
        Value::Bool(value == "true")
    } else if value == "null" {
        Value::Null
    } else {
        Value::ProgramObject(value.to_string())
    }
}