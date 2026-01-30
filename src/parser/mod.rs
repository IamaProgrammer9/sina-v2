mod expressions;
mod variables;
use expressions::Expr;
use crate::{lexer::tokens::Token, parser::variables::parse_variable_declaration};

pub fn parse_tokens(tokens: Vec<Token>) {
    let current_expression_type: Option<Expr> = None;
    for (index, token) in tokens.iter().enumerate() {
        // Variable declaration
        if *token == Token::Let || *token == Token::Const {
            if current_expression_type.is_none() {
                parse_variable_declaration(&tokens, index);
            }
        }
    }
}
