use crate::lexer::tokens::Token;
use crate::parser::expressions::{FunctionCall, Value};
use crate::parser::utils::get_expression_end;

pub fn create_function_call_expression(tokens: &[Token], start: usize) -> (FunctionCall, usize) {
    todo!()
}

/// Get the arguments of a function call expression.
/// # Arguments
/// - `tokens`: a slice of the currently parsed code block's tokens.
/// - `start`: the index of the <i>left parenthesis</i> of the call.
/// # Returns
/// Vec<[Value]>
pub fn get_call_arguments(tokens: &[Token], start: usize) -> Vec<Value> {
    let end = get_expression_end(tokens, start);
    let call_tokens = &tokens[start+1..end];
    // Left and right parenthesis number to not count internal tuples and function call's arguments as arguments
    let mut left_parenthesis_number = 0;
    let mut right_parenthesis_number = 0;
    // The index of the previous seperator (comma), used to indicate
    for (i, arg) in call_tokens.iter().enumerate() {
        if arg == &Token::RightParenthesis {
            right_parenthesis_number += 1;
        }
        if arg == &Token::LeftParenthesis {
            left_parenthesis_number += 1;
        }
        // Skip the token if the left parenthesis no. is not equal to the right, which means that we are inside another tuple.
        if left_parenthesis_number != right_parenthesis_number {
            continue;
        }

    }
    todo!()
}
