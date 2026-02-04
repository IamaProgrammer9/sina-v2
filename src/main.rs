use crate::file_handler::{file_exists, get_extension};
use crate::lexer::tokens::Token;
use crate::parser::expressions::Expr;

mod tree_objects;
mod cwd;
mod file_handler;
mod file_reader;
mod parser;
mod evaluator;
mod lexer;
mod types;
mod runtime;
mod standard_library;

fn main() {
    // Getting the path in which the user is running the sina command in the terminal with
    let cwd = cwd::get_cwd().unwrap();
    // Getting the content of the file to run
    let file_path = file_handler::get_file_path(cwd.to_str().unwrap());
    // Checking that the file exists
    if !file_exists(&file_path) {
        eprintln!("{} could not be found", file_path);
        std::process::exit(1);
    };
    // Checking if it's a .sina file
    if get_extension(&file_path) != "sina" {
        eprintln!("Only .sina files are supported");
        std::process::exit(1);
    }
    // Getting the content of the file
    let file_content = file_reader::read_file(&file_path);
    // Parse the main file and turn it into an AST so it can be executed later
    // parser::parse_code_block(file_content);
    start_interpreter(file_path, file_content);
}

/// Runs the interpreter on the provided file content.
/// # Arguments
/// * `file_content` - A vector of strings, each representing a line of the source file.
/// # Flow
/// The function executes the main stages of the interpreter in the following order:
/// 1. `Lexer` - Converts the file content into [lexer::tokens::Token] for the parser.
/// 2. `Parser` - Parses the tokens into an Abstract Syntax Tree (AST).
/// 3. `Evaluator` - Evaluates the AST expressions and produces application results.
fn start_interpreter(file_name: String, file_content: Vec<String>) {
    // Lex the file to turn it into tokens
    let tokens: Vec<Token> = lexer::lex_file(file_content);
    // Parse those tokens and turn them into meaningful expressions
    let expressions: Vec<Expr> = parser::parse_tokens(tokens);
    // Evaluate those tokens
    evaluator::evaluate(file_name, &expressions);
}
