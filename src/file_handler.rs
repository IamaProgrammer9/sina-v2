use std::env;
use std::path::Path;

pub fn get_file_path(cwd: &str) -> String {
    let args: Vec<String> = env::args().collect();
    if !args.len() == 2 {
        eprintln!("Usage: {} <file_name>", args[0]);
        std::process::exit(1);
    }
    let file_name: &str = &args[1];
    let file_path = format!("{}/{}", cwd, file_name);
    file_path
}

pub fn file_exists(file_path: &str) -> bool {
    let path = Path::new(file_path);
    Path::exists(path)
}

pub fn get_extension(file_path: &str) -> &str {
    let path = Path::new(file_path);
    let extension = path.extension();
    if extension.is_some() {
        extension.unwrap().to_str().unwrap()
    } else {
        ""
    }
}
