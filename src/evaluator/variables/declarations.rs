use crate::parser::expressions::VariableDeclaration;
use crate::runtime::environment::assign_variable;
use crate::runtime::structs::variables::Variable;
use crate::runtime::utils::create_runtime_variable_from_declaration;

pub fn evaluate_variable_declaration(file_name: String, declaration: &VariableDeclaration) {
    // Get the variable data
    let name: String = declaration.name.clone();
    let variable: Variable = create_runtime_variable_from_declaration(file_name.clone(), &declaration);
    // Add it to the global tree
    assign_variable(file_name, name, variable);
}
