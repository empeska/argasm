#[derive(Debug, Clone, PartialEq)]
pub enum ArgumentType {
    Flag,
    Option,
    Positional,
}

#[derive(Debug, PartialEq)]
pub struct Argument {
    pub name: String,
    pub short: Option<char>,
    pub long: Option<String>,
    pub description: Option<String>,

    pub required: bool,
    pub argument_type: ArgumentType,
    pub default_value: Option<String>,
}

impl Argument {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            short: None,
            long: None,
            description: None,
            required: false,
            argument_type: ArgumentType::Option,
            default_value: None,
        }
    }

    pub fn short(mut self, short_name: char) -> Self {
        self.short = Some(short_name);
        self
    }
    pub fn long(mut self, long_name: impl Into<String>) -> Self {
        self.long = Some(long_name.into());
        self
    }
    pub fn description(mut self, long_name: impl Into<String>) -> Self {
        self.description = Some(long_name.into());
        self
    }
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }
    pub fn argument_type(mut self, argument_type: ArgumentType) -> Self {
        self.argument_type = argument_type;
        self
    }
    pub fn default_value(mut self, default_value: impl Into<String>) -> Self {
        self.default_value = Some(default_value.into());
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn create_arg_pair(
        name: String,
        short: Option<char>,
        long: Option<String>,
        description: Option<String>,
        required: bool,
        argument_type: ArgumentType,
        default_value: Option<String>,
    ) -> (Argument, Argument) {
        let expected = Argument {
            name: name.clone(),
            short: short,
            long: long.clone(),
            description: description.clone(),
            required: required,
            argument_type: argument_type.clone(),
            default_value: default_value.clone(),
        };

        let mut constructed = Argument::new(&name);
        if let Some(s) = short {
            constructed = constructed.short(s);
        }
        if let Some(l) = long {
            constructed = constructed.long(l);
        }
        if let Some(d) = description {
            constructed = constructed.description(d);
        }
        if required {
            constructed = constructed.required();
        }
        constructed = constructed.argument_type(argument_type);
        if let Some(v) = default_value {
            constructed = constructed.default_value(v);
        }

        (constructed, expected)
    }
    #[test]
    fn check_construction() {
        let test_cases = vec![
            create_arg_pair(
                "verbose".into(),
                Some('v'),
                Some("verbose".into()),
                Some("Enable verbose output".into()),
                false,
                ArgumentType::Flag,
                None,
            ),
            create_arg_pair(
                "output".into(),
                Some('o'),
                Some("output".into()),
                Some("Output file".into()),
                true,
                ArgumentType::Option,
                Some("out.txt".into()),
            ),
            create_arg_pair(
                "input".into(),
                None,
                Some("input-file".into()),
                None,
                true,
                ArgumentType::Option,
                None,
            ),
            create_arg_pair(
                "help".into(),
                Some('h'),
                None,
                Some("Display help".into()),
                false,
                ArgumentType::Flag,
                None,
            ),
            create_arg_pair(
                "config".into(),
                None,
                None,
                None,
                false,
                ArgumentType::Option,
                Some("config.toml".into()),
            ),
        ];

        for (constructed, expected) in test_cases {
            assert_eq!(constructed, expected);
        }
    }
}
