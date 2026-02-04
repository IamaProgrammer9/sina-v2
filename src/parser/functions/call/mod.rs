use crate::lexer::tokens::Token;
use crate::parser::expressions::{FunctionCall, Value};
use crate::parser::utils::get_expression_end;
use crate::parser::variables::utils::token_to_value;

/// Creates a [FunctionCall] enum.
/// # Arguments
/// - `tokens`: a slice of the currently parsed code block's tokens.
/// - `start`: the index of the <i>Identifier</i> that marks the name of the function to call.
/// # Returns
/// [FunctionCall] enum.
pub fn create_function_call_expression(tokens: &[Token], start: usize) -> (FunctionCall, usize) {
    let end = get_expression_end(tokens, start+1);
    let name_token = &tokens[start];
    let arguments = get_call_arguments(tokens, start+1, end);
    let name = if let Token::Identifier(s) = name_token {
        s.clone() // clone because name_token is a reference
    } else {
        panic!("Expected identifier!");
    };
    let function_call: FunctionCall = FunctionCall {
        name,
        arguments,
    };
    (function_call, end)
}

/// Get the arguments of a function call expression.
/// # Arguments
/// - `tokens`: a slice of the currently parsed code block's tokens.
/// - `start`: the index of the <i>left parenthesis</i> of the call.
/// # Returns
/// Vec<[Value]>
pub fn get_call_arguments(tokens: &[Token], start: usize, end: usize) -> Vec<Value> {
    // The index of the right parenthesis marking the end of the function call
    // The tokens of this function call only
    let call_tokens = &tokens[start+1..end];
    // Left and right parenthesis number to not count internal tuples and function call's arguments as arguments
    let mut left_parenthesis_number = 0;
    let mut right_parenthesis_number = 0;
    // The index of the previous seperator (comma), used to indicate the token indicating the current argument
    let mut last_seperator_index: usize = 0;
    // The arguments to return
    let mut arguments: Vec<Value> = Vec::new();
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
        if arg == &Token::Comma {
            let token = &call_tokens[last_seperator_index..i][0];
            let value: Value = token_to_value(token);
            arguments.push(value);
            last_seperator_index = i+1;
        }
    }
    // Handle the last word
    let last_token = &call_tokens[last_seperator_index..][0];
    let value: Value = token_to_value(last_token);
    arguments.push(value);

    arguments
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_call_arguments() {
        let tokens = vec![
            Token::Identifier(String::from("test")),
            Token::LeftParenthesis,
            Token::Int(5),
            Token::Comma,
            Token::Identifier(String::from("test_var")),
            Token::RightParenthesis,
        ];
        let start: usize = 1;
        assert_eq!(
            get_call_arguments(&tokens, start, 5),
            vec![Value::Int(5), Value::ProgramObject(vec![Token::Identifier(String::from("test_var"))])]
        )
    }
}
