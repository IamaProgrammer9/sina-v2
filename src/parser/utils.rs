use crate::lexer::tokens::Token;

pub fn get_expression_end(tokens: &[Token], left_parenthesis_start: usize) -> usize {
    let start = left_parenthesis_start;
    let mut left_parenthesis_number = 0;
    let mut right_parenthesis_number = 0;
    for (index, token)  in tokens[start..].iter().enumerate() {
        if token == &Token::LeftParenthesis {
            left_parenthesis_number += 1;
        }
        if token == &Token::RightParenthesis {
            right_parenthesis_number += 1;
        }
        if left_parenthesis_number == right_parenthesis_number {
            return index+start;
        }
    }
    // Missing right parenthesis
    eprintln!("Expected ')' at end of expression");
    std::process::exit(1);
}
