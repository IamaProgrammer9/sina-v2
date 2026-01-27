use crate::parser::variables::create_variable_declaration;

mod expressions;
mod variables;
mod lexer;

use expressions::Expr;

pub fn parse_code_block(content: Vec<String>) -> Vec<Expr> {
    let mut content_ast: Vec<Expr> = Vec::new();

    for (line_number, line) in content.iter().enumerate() {
        // Trim the line to properly parse
        let trimmed_line = line.trim_start().trim_end();

        // Skip line if it's empty
        if trimmed_line.is_empty() {
            continue;
        }

        // Checking the type of the line
        if line.starts_with("let") || line.starts_with("const") {
            let variable_declaration = create_variable_declaration(line);
            content_ast.push(Expr::VariableDeclaration(variable_declaration));
        }
    }
    
    content_ast
}