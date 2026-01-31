use crate::{lexer::tokens::Token, parser::variables::utils::get_type_from_value_token};

#[derive(Debug, PartialEq, Clone)]
pub struct VariableDeclarationParts {
    pub is_constant: bool,
    pub name: Token,
    pub _type: Token,
    pub value: Token,
}


