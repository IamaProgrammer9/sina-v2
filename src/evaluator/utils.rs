use crate::lexer::tokens::Token;
use crate::runtime::environment::get_variable_value;
use crate::runtime::structs::variables::RuntimeValue;

/// Gets the [RuntimeValue] of a ProgramObject.
/// # Arguments
/// - `file_name`: The name of the currently parsed file.
/// - `program_object`: A vector of [Token] enums.
/// # Returns
/// [RuntimeValue].
pub fn get_program_object_value(file_name: String, program_object: Vec<Token>) -> RuntimeValue {
    // Only deal with the first element (early version doesn't include binary operations)
    let first_token = program_object.get(0).unwrap();
    // Check if the first value is an identifier
    if let Token::Identifier(name) = first_token {
        let value = get_variable_value(file_name, name.clone());
        value
    } else {
        eprintln!("Error happened while acquiring program object value");
        std::process::exit(1);
    }
}