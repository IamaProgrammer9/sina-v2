use crate::{lexer::tokens::Token, parser::variables::utils::get_type_from_value_token};

struct VariableDeclarationParts {
    is_constant: bool,
    name: Token,
    _type: Token,
    value: Token,
}

pub fn get_variable_declaration_tokens(
    tokens: &[Token],
    start: usize,
) -> VariableDeclarationParts {
    let mut is_constant = false;
    let mut name: Option<Token> = None;
    let mut _type: Option<Token> = None;
    let mut value: Option<Token> = None;
    let mut type_specified = false;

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
                break;
            }

            _ => {}
        }
    }

    // Final validation
    let name = name.expect("Variable declaration missing name");
    let _type = _type.expect("Variable declaration missing type");
    let value = value.expect("Variable declaration missing value");

    VariableDeclarationParts {
        is_constant,
        name,
        _type,
        value,
    }
}

