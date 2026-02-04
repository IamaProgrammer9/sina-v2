mod variables;
pub mod utils;
mod function_calls;

use crate::evaluator::function_calls::evaluate_function_call;
use crate::evaluator::variables::declarations::evaluate_variable_declaration;
use crate::parser::expressions::Expr;

pub fn evaluate(file_name: String, expressions: &[Expr]) {
    for expr in expressions {
        if let Expr::VariableDeclaration(declaration) = expr {
            evaluate_variable_declaration(file_name.clone(), declaration);
        } else if let Expr::FunctionCall(function_call) = expr {
            evaluate_function_call(file_name.clone(), function_call);
        }
    }
}
