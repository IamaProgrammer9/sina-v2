mod variables;
use crate::evaluator::variables::declarations::evaluate_variable_declaration;
use crate::parser::expressions::Expr;

pub fn evaluate(expressions: &[Expr]) {
    for expr in expressions {
        if let Expr::VariableDeclaration(declaration) = expr {
            evaluate_variable_declaration(declaration);
        }
    }
}
