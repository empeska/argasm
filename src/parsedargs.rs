use std::collections::HashMap;

pub struct ParsedArgs {
    arg_values: HashMap<String, String>,
}

impl ParsedArgs {
    /// Creates a new collection of argument value pairs
    pub fn new(arg_values: HashMap<String, String>) -> Self {
        Self { arg_values }
    }
    /// Returns a reference to the value corresponding to the argument name if it exists.
    pub fn get(&self, argument_name: &str) -> Option<&String> {
        self.arg_values.get(argument_name)
    }
}
