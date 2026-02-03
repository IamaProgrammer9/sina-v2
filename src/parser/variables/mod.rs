use crate::lexer::tokens::{Token, Type};
use crate::parser::expressions::{Expr, Value, ValueType};
use crate::parser::expressions::VariableDeclaration;
use crate::parser::variables::utils::{get_type_from_value_token, token_to_type, token_to_value};
use crate::parser::variables::validators::VariableDeclarationParts;

mod validators;
pub mod utils;

/// Parses a variable declaration statement and turns it into a [VariableDeclaration] expression.
/// # Arguments
/// `tokens`: a borrowed slice (&\[Token\]) of the currently parsed code block's tokens.
/// `start`: the index of the Token in which the declaration statement begins.
/// # Returns
/// A tuple containing a [VariableDeclaration] and a `usize` representing the end of the expression.
pub fn parse_variable_declaration(tokens: &[Token], start: usize) -> (VariableDeclaration, usize) {
    // Getting the main parts of the expression
    let (declaration_parts, end_index): (VariableDeclarationParts, usize) = get_variable_declaration_tokens(tokens, start);
    // Turning VariableDeclarationParts into valid ValueDeclaration attributes
    let is_constant = declaration_parts.is_constant;
    let name = match &declaration_parts.name {
        Token::Identifier(s) => s.clone(),
        _ => panic!("Expected identifier for variable name"),
    };
    let expected_type: ValueType = token_to_type(&declaration_parts._type);
    let value: Value = token_to_value(&declaration_parts.value);
    // Turn the extracted attributes into a VariableDeclaration
    let decl: VariableDeclaration = VariableDeclaration {
        is_constant,
        name,
        expected_type,
        value,
    };
    (decl, end_index)
}

/// Parses a declaration statement and extracts all declaration parts from it, raises an error if
/// it's invalid.
/// # Arguments
/// - `tokens`: All the tokens of the code block.
/// - `start`: The start of the declaration statement (Let or Const token).
/// # Returns
/// A tuple containing:
/// 1. a [parser::variables::validators::VariableDeclarationParts] Struct.
/// 2. a `usize` determining the end index of the declaration statement.
pub fn get_variable_declaration_tokens (
    tokens: &[Token],
    start: usize,
) -> (VariableDeclarationParts, usize) {
    let mut is_constant = false;
    let mut name: Option<Token> = None;
    let mut _type: Option<Token> = None;
    let mut value: Option<Token> = None;
    let mut type_specified = false;
    let mut end_index: usize = 0;

    for (i, c) in tokens[start..].iter().enumerate() {
        match i {
            // let | const
            0 => match c {
                Token::Let => is_constant = false,
                Token::Const => is_constant = true,
                _ => {
                    eprintln!("Expected let or const at variable declaration");
                    std::process::exit(1);
                }
            },

            // identifier
            1 => {
                if !matches!(c, Token::Identifier(_)) {
                    eprintln!("Expected identifier in variable declaration");
                    std::process::exit(1);
                }
                name = Some(c.clone());
            }

            // : | =
            2 => {
                if matches!(c, Token::Colon) {
                    type_specified = true;
                } else if !matches!(c, Token::Equal) {
                    eprintln!("Expected ':' or '=' after identifier");
                    std::process::exit(1);
                }
            }

            // type | value
            3 => {
                if type_specified {
                    if !matches!(c, Token::Type(_)) {
                        eprintln!("Expected type after ':'");
                        std::process::exit(1);
                    }
                    _type = Some(c.clone());
                } else {
                    value = Some(c.clone());
                    _type = Some(get_type_from_value_token(value.as_ref().unwrap()));
                    end_index = i;
                    break;
                }
            }

            // =
            4 => {
                if !matches!(c, Token::Equal) {
                    eprintln!("Expected '=' after type");
                    std::process::exit(1);
                }
            }

            // value
            5 => {
                value = Some(c.clone());
                end_index = i;
                break;
            }

            _ => {}
        }
    }

    // Final validation
    let name = name.expect("Variable declaration missing name");
    let _type = _type.expect("Variable declaration missing type");
    let value = value.expect("Variable declaration missing value");

    (
        VariableDeclarationParts {
            is_constant,
            name,
            _type,
            value,
        },
        end_index,
    )
}

