use std::collections::HashMap;
use std::sync::Mutex;
use once_cell::sync::Lazy;
use crate::runtime::structs::variables::{RuntimeValue, Variable};

#[derive(Debug, PartialEq, Clone)]
pub struct File {
    pub variables: HashMap<String, Variable>,
}

/// The global object containing all the memory related objects
/// # Structure
/// a HashMap of <Strings, [File]>, where each file has its own variables.
pub static GLOBAL_ENV: Lazy<Mutex<HashMap<String, File>>> = Lazy::new(|| {
    Mutex::new(HashMap::new())
});

/// Adds a new variable to a specific file in the [GLOBAL_ENV] HashMap.
/// # Arguments
/// - `file_name`: String of the file's name to add variable to.
/// - `name`: &str of the variable's name.
/// - `variable`: a [Variable] enum.
/// # Panics
/// - If the variable already exists in the intended file.
/// # Usage
/// Used by the evaluator to add variables to the [GLOBAL_ENV] at runtime.
pub fn assign_variable(file_name: String, name: String, variable: Variable) {
    let mut env = GLOBAL_ENV.lock().unwrap();
    // Add the file to the global environment if it doesn't exist
    if !env.contains_key(&file_name) {
        env.insert(file_name.clone(), File { variables: HashMap::new() });
    }
    // Acquiring the file
    let file = env.get_mut(&file_name).unwrap();
    // Raise an error if a variable with the same name already exists in the file
    if file.variables.contains_key(&name) {
        eprintln!("Variable with name {} already exists at {}", name, file_name);
        std::process::exit(1);
    }
    // Add the variable to the file
    file.variables.insert(name, variable);
}

/// Gets the [RuntimeValue] of a variable.
/// # Arguments
/// - `file_name`: The name of the currently parsed file.
/// - `name`: The name of the variable to get the value of.
/// # Returns
/// [RuntimeValue].
pub fn get_variable_value(file_name: String, name: String) -> RuntimeValue {
    let mut env = GLOBAL_ENV.lock().unwrap();
    // Check if the file exists
    if !env.contains_key(&file_name) {
        eprintln!("Attempted to access a variable from a non-existing file {}", file_name);
        std::process::exit(1);
    }
    let file = env.get_mut(&file_name).unwrap();
    if !file.variables.contains_key(&name) {
        eprintln!("Variable with name {} not found", name);
        std::process::exit(1);
    }
    file.variables.get_mut(&name).unwrap().value.clone()
}
