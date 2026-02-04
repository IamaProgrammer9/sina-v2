use crate::parser::expressions::Value;
use std::collections::HashMap;

mod print;

/// The main Type for built-in Functions.
/// # Args
/// `&str`: the name of the currently parsed file.
/// `&[Value]`: slice of the provided function arguments.
type BuiltinFn = fn(&str, &[Value]) -> Value;

pub fn builtins() -> HashMap<String, BuiltinFn> {
    let mut map: HashMap<String, BuiltinFn> = HashMap::new();

    map.insert("println".to_string(), print::sina_println);

    map
}
