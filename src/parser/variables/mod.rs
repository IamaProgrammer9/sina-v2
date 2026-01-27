mod extractors;
use crate::parser::expressions::{VariableDeclaration, ValueType, Value};
use crate::parser::variables::extractors::get_value_ast_from_string;

pub fn create_variable_declaration(line: &str) -> VariableDeclaration {
    let is_constant: bool = is_constant(line);
    let trimmed_line = line.trim_start_matches("let").trim_start_matches("const").trim_start();
    let seperator_index: usize = get_seperator_index(trimmed_line);
    let equal_index: usize = get_equal_index(trimmed_line);
    let var_name: &str = get_variable_name(trimmed_line, seperator_index);
    let var_type: ValueType = get_variable_type(trimmed_line, seperator_index, equal_index);
    let var_value_str = get_var_value_as_str(trimmed_line, equal_index);
    let var_value: Value = get_value_ast_from_string(&var_value_str);
    
    VariableDeclaration {
        is_constant: is_constant,
        name: var_name.to_string(),
        expected_type: var_type,
        value: var_value,
    }
}

fn is_constant(line: &str) -> bool {
    if line.starts_with("let") {
        false
    } else if line.starts_with("const") {
        true
    } else {
        eprintln!("Unknown expression type at {}", line);
        std::process::exit(1);
    }
}

/// Extracts the variable name from a VariableDeclaration statement.
/// # Arguments
/// `line`: &str of the declaration statement.
/// `seperator_index`: usize of the seperator between the variable name and value.
/// # Returns
/// `&str` of the variables name.
/// # Example
/// `let x: int = 3;` -> `x`
fn get_variable_name(line: &str, seperator_index: usize) -> &str {
    line[..seperator_index].trim()
}

/// Gets the equal sign index of a VariableDeclaration statement.
/// # Returns
/// usize
/// # Example
/// `let x: int = 3;` -> `11`
fn get_equal_index(line: &str) -> usize {
    for (i, c) in line.char_indices() {
        if c == '=' {
            return i;
        }
    }
    eprintln!("Could not find '=' in variable declaration at {}", line);
    std::process::exit(1);
}

/// Gets the seperator between the variable name and type of a VariableDeclaration statement.
/// # Returns
/// usize
/// # Example
/// `let x: int = 3;` -> `5`
fn get_seperator_index(line: &str) -> usize {
    for (i, c) in line.char_indices() {
        if c == ':' {
            return i
        }
    }
    eprintln!("Expected a seperator index at {}", line);
    std::process::exit(1);
}

/// Gets the variable type from a variable declaration expression.
/// # Arguments
/// `line`: &str of the variable declaration expression.
/// `seperator_index`: usize of the seperator index between the variable name and value.
/// `equal_index`: The index of the equal sign in the expression.
/// # Returns
/// ValueType
/// # Example
/// `let x: int = 3` -> `ValueType::Int`
fn get_variable_type(line: &str, seperator_index: usize, equal_index: usize) -> ValueType {
    let value_type_str: &str = line[seperator_index+1..equal_index].trim();
    match value_type_str {
        "bool" => ValueType::Bool,
        "int" => ValueType::Int,
        "float" => ValueType::Float,
        "str" => ValueType::Str,
        _ => {
            eprintln!("Unknown type '{}' at {}", value_type_str, line);
            std::process::exit(1);
        }
    }
}

fn get_var_value_as_str(line: &str, equal_index: usize) -> String {
    line.trim_end_matches(";")[equal_index+1..].trim_start().trim_start().to_string()
}
