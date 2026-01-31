use crate::lexer::tokens::Token;

mod validators;
mod utils;

pub fn parse_variable_declaration(tokens: &[Token], start: usize) -> Token {
    //-- Validating --//
    // First token must start with let or const
    if tokens[0] != Token::Let && tokens[0] != Token::Const {
        eprintln!("Error: Variable declaration must start with 'let' or 'const'");
        std::process::exit(1);
    }
    // Second token must be an Identifier
    if !matches!(tokens[1], Token::Identifier(_)) {
        eprintln!("Error: Expected identifier after variable declaration");
        std::process::exit(1);
    }
    // Third token must be a Colon
    if tokens[2] != Token::Colon {
        eprintln!("Error: Expected ':' after identifier in variable declaration");
        std::process::exit(1);
    }
    // Fourth token must be a Type or Identifier (user defined types)
    if !matches!(tokens[3], Token::Type(_)) && !matches!(tokens[3], Token::Identifier(_)) {
        eprintln!("Error: Expected type or identifier after ':' in variable declaration");
        std::process::exit(1);
    }
    todo!()
}