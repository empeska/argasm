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
    pub fn get(&self, argument_name: &str) -> Option<&str> {
        self.arg_values.get(argument_name).map(|x| x.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn getting_valid_argument() {
        let arg_values = HashMap::from([
            (String::from("test1"), String::from("1")),
            (String::from("test2"), String::from("2")),
            (String::from("test3"), String::from("3")),
        ]);
        let args = ParsedArgs::new(arg_values);

        assert_eq!(args.get("test1"), Some("1"));
        assert_eq!(args.get("test2"), Some("2"));
        assert_eq!(args.get("test3"), Some("3"));
        assert_eq!(args.get("doesn't exist"), None);
    }
}
