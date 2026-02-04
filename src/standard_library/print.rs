use crate::parser::expressions::Value;
use crate::runtime::utils::create_runtime_value_from_parser_value;

pub fn sina_println(file_name: &str, args: &[Value]) -> Value {
    // Loop over each argument and print it in the same line
    for (i, arg) in args.iter().enumerate() {
        let runtime_value =
            create_runtime_value_from_parser_value(file_name.to_string(), arg);
        if i > 0 {
            print!(" ");
        }
        print!("{}", runtime_value.as_string());
    }
    // Break the line
    println!();
    Value::Null
}
