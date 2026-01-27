use crate::lexer::tokens::Token;
use crate::lexer::utils::get_char_index;

pub fn lex_declaration_statement(line: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut trimmed_line: &str;
    // Let/const token
    if line.starts_with("let") {
        tokens.push(Token::Let);
        trimmed_line = &line.trim_start_matches("let");
    } else if line.starts_with("const") {
        tokens.push(Token::Const);
        trimmed_line = &line.trim_start_matches("const");
    } else {
        eprintln!("Wrong variable declaration statement {}", line);
        std::process::exit(1);
    }
    // Get the seperator index (column that separates variable name from type
    let seperator_index = get_char_index(trimmed_line, ":");
    if seperator_index.is_none() {
        eprintln!("Could not find : at variable declaration at {}", line);
        std::process::exit(1);
    }
    // Get the equal index (separates variable type from name)
    let equal_index = get_char_index(trimmed_line, "=");
    if equal_index.is_none() {
        eprintln!("Could not find = at variable declaration at {}", line);
        std::process::exit(1);
    }
    // Get the var name as a string
    let var_name: String = get_var_name_from_declaration(trimmed_line, seperator_index.unwrap());
    // Add it as a Token::Identifier
    tokens.push(Token::Identifier(var_name));
    //
    todo!()
}

pub fn get_var_name_from_declaration(line: &str, seperator_index: usize) -> String {
    return line[..seperator_index].trim_start().trim_end().to_string();
}
