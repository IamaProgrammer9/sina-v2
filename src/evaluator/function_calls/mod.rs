use crate::parser::expressions::FunctionCall;
use crate::standard_library::builtins;

pub fn evaluate_function_call(file_name: String, function_call: &FunctionCall) {
    let function_name = function_call.name.clone();
    // Checking if it's a built in function
    let built_ins = builtins();
    if built_ins.contains_key(&function_name) {
        built_ins.get(&function_name).unwrap().clone()(&file_name, &function_call.arguments);
    }
}