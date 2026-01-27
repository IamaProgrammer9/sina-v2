use crate::file_handler::{file_exists, get_extension};

mod tree_objects;
mod cwd;
mod file_handler;
mod file_reader;
mod parser;
mod executer;
mod lexer;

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
    parser::parse_code_block(file_content);
}
