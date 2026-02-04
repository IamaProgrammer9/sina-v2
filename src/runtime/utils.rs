use crate::evaluator::utils::get_program_object_value;
use crate::runtime::structs::variables::Variable;
use crate::parser::expressions::VariableDeclaration;
use crate::runtime::structs::variables::RuntimeValue;
use crate::parser::expressions::Value;

/// Creates a [RuntimeValue] from a [VariableDeclaration].
/// # Arguments
/// `declaration`: a [VariableDeclaration] struct.
/// # Returns
/// a [RuntimeValue] object.
pub fn create_runtime_value_from_declaration(file_name: String, declaration: &VariableDeclaration) -> Variable {
    let is_constant: bool = declaration.is_constant;
    let value = create_runtime_value_from_parser_value(file_name, &declaration.value);
    Variable {
        is_constant,
        value,
    }
}

/// Creates a runtime value ([RuntimeValue]) from a parser value ([Value]).
/// # Arguments
/// `parser_value`: a parser Value enum.
/// # Returns
/// A runtime value [RuntimeValue].
/// # Usage
/// Used to turn the Value enum used in the parser to a Value enum used in runtime.
pub fn create_runtime_value_from_parser_value(file_name: String, parser_value: &Value) -> RuntimeValue {
    match parser_value {
        Value::Int(i) => RuntimeValue::Int(i.clone()),
        Value::Float(f) => RuntimeValue::Float(f.clone()),
        Value::Bool(b) => RuntimeValue::Bool(b.clone()),
        Value::Str(s) => RuntimeValue::Str(s.clone()),
        Value::ProgramObject(s) => get_program_object_value(file_name, s.clone()),
        Value::Null => RuntimeValue::Null,
    }
}
