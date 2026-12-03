use std::collections::{HashMap, HashSet};

use crate::{
    Argument, ConfigError, ParsedArgs, argument::ArgumentType, error::ArgError
};

pub struct Parser {
    args: Vec<Argument>,
    raw_args: Vec<String>,
}

impl Parser {
    pub fn new(args: Vec<Argument>) -> Result<Self, ConfigError> {
        Self::validate_args(&args)?;
        Ok(Self {
            args,
            raw_args: std::env::args().skip(1).collect(),
        })
    }

    pub fn parse(&self) -> Result<ParsedArgs, ArgError> {
        let mut parsed: HashMap<String, String> = HashMap::new();
        parsed.extend(self.parse_short()?);
        parsed.extend(self.parse_long()?);
        parsed.extend(self.parse_positional()?);
        
        for arg in &self.args {
            if arg.required && !parsed.contains_key(&arg.name) {
                return Err(ArgError::MissingRequired(arg.name.clone()));
            }
        }
        Ok(ParsedArgs::new(parsed))
    }

    fn validate_args(args: &[Argument]) -> Result<(), ConfigError> {
        let mut names: HashSet<&str> = HashSet::new();
        let mut shorts: HashSet<char> = HashSet::new();
        let mut longs: HashSet<&str> = HashSet::new();

        for arg in args {
            if !names.insert(arg.name.as_str()) {
                return Err(ConfigError::DuplicateName(arg.name.clone()));
            }

            if let Some(c) = arg.short {
                if !shorts.insert(c) {
                    return Err(ConfigError::DuplicateShort(c));
                }
            }

            if let Some(l) = &arg.long {
                if !longs.insert(l) {
                    return Err(ConfigError::DuplicateLong(l.clone()));
                }
            }
        }

        Ok(())
    }

    fn parse_short(&self) -> Result<HashMap<String, String>, ArgError> {
        let mut expect_value = false;
        let mut previous_arg = String::new();
        let mut result: HashMap<String, String> = HashMap::new();

        for arg in &self.raw_args {
            if expect_value {
                result.insert(previous_arg.clone(), arg.to_string());
                expect_value = false;
                continue;
            }
            if !Self::is_short(arg) {
                continue;
            }
            match self.find_arg_by_short(&Self::get_short(arg)) {
                Some(a) => {
                    if a.argument_type == ArgumentType::Flag {
                        result.insert(a.name.clone(), "true".to_string());
                    } else {
                        previous_arg = a.name.clone();
                        expect_value = true;
                    }
                }
                None => continue,
            }
        }
        Ok(result)
    }

    fn is_short(arg: &str) -> bool {
        arg.starts_with('-') && !arg.starts_with("--") && arg.len() > 1
    }

    fn get_short(arg: &str) -> char {
        arg.chars()
            .nth(1)
            .expect("Short flag did not have second letter")
    }

    fn find_arg_by_short(&self, short: &char) -> Option<&Argument> {
        for argument in &self.args {
            if argument.short == Some(*short) {
                return Some(argument);
            }
        }
        None
    }

    fn parse_long(&self) -> Result<HashMap<String, String>, ArgError> {
        let mut expect_value = false;
        let mut previous_arg = String::new();
        let mut result: HashMap<String, String> = HashMap::new();

        for arg in &self.raw_args {
            if expect_value {
                result.insert(previous_arg.clone(), arg.to_string());
                expect_value = false;
                continue;
            }
            if !Self::is_long(arg) {
                continue;
            }
            match self.find_arg_by_long(&Self::get_long(arg)) {
                Some(a) => {
                    if a.argument_type == ArgumentType::Flag {
                        result.insert(a.name.clone(), "true".to_string());
                    } else {
                        previous_arg = a.name.clone();
                        expect_value = true;
                    }
                }
                None => continue,
            }
        }
        Ok(result)
    }

    fn is_long(arg: &str) -> bool {
        arg.starts_with("--") && arg.len() > 2
    }

    fn get_long(arg: &str) -> String {
        arg[2..].to_string()
    }

    fn find_arg_by_long(&self, long: &str) -> Option<&Argument> {
        for argument in &self.args {
            if argument.long == Some(long.to_string()) {
                return Some(argument);
            }
        }
        None
    }
    fn parse_positional(&self) -> Result<HashMap<String, String>, ArgError> {
        let mut result: HashMap<String, String> = HashMap::new();
        let mut expect_value = false;
        let mut positional_arguments = self.get_positional_args().into_iter();

        for arg in &self.raw_args {
            if expect_value {
                expect_value = false;
                continue;
            }
            if Self::is_long(arg) || Self::is_short(arg) {
                expect_value = true;
                continue;
            }
            let arg_name = match positional_arguments.next() {
                Some(a) => &a.name,
                None => {
                    return Err(ArgError::ParseError {
                        argument: arg.clone(),
                        details: "Non-expected argument".to_string(),
                    });
                }
            };
            result.insert(arg_name.clone(), arg.clone());
        }
        Ok(result)
    }

    fn get_positional_args(&self) -> Vec<&Argument> {
        let mut result = Vec::new();
        for arg in &self.args {
            if Self::is_positional(arg) {
                result.push(arg);
            }
        }
        result
    }
    fn is_positional(arg: &Argument) -> bool {
        arg.argument_type == ArgumentType::Positional
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn format_as_args(input: &str) -> Vec<String> {
        let mut res = Vec::new();
        let mut cur = String::new();
        let mut quote = None;

        for c in input.chars() {
            if quote == Some(c) {
                quote = None;
            } else if quote.is_none() && (c == '"' || c == '\'') {
                quote = Some(c);
            } else if quote.is_none() && c.is_whitespace() {
                if !cur.is_empty() {
                    res.push(std::mem::take(&mut cur));
                }
            } else {
                cur.push(c);
            }
        }
        if !cur.is_empty() {
            res.push(cur);
        }
        res
    }
    fn create_parser(args: Vec<Argument>, raw_args_string: &str) -> Parser {
        let raw_args = format_as_args(raw_args_string);
        Parser { args, raw_args }
    }
    #[test]
    fn check_parse_short() {
        let args = vec![
            Argument::new("port").short('p'),
            Argument::new("input").short('i'),
            Argument::new("output").short('o'),
        ];
        let parser = create_parser(
            args,
            "-p 8080 -i input.txt -o \"/path/to/out put.txt\"",
        );
        let output = parser.parse_short().expect("Błąd parsowania: ");
        assert_eq!(output.get("port").unwrap(), "8080");
        assert_eq!(output.get("input").unwrap(), "input.txt");
        assert_eq!(output.get("output").unwrap(), "/path/to/out put.txt");
    }
    #[test]
    fn check_parse_long() {
        let args = vec![
            Argument::new("port").long("port".to_string()),
            Argument::new("input").long("input".to_string()),
            Argument::new("output").long("output".to_string()),
            Argument::new("foo bar").long("foo-bar".to_string()),
        ];
        let parser = create_parser(
            args,
            "--port 8080 --foo-bar \"bar foo\" --input input.txt --output \"/path/to/out put.txt\"",
        );
        let output = parser.parse_long().expect("Błąd parsowania: ");
        assert_eq!(output.get("port").unwrap(), "8080");
        assert_eq!(output.get("input").unwrap(), "input.txt");
        assert_eq!(output.get("output").unwrap(), "/path/to/out put.txt");
        assert_eq!(output.get("foo bar").unwrap(), "bar foo");
    }
    #[test]
    fn check_parse_positional() {
        let args = vec![
            Argument::new("foo").argument_type(ArgumentType::Positional),
            Argument::new("bar").argument_type(ArgumentType::Positional),
            Argument::new("output").argument_type(ArgumentType::Positional),
        ];
        let parser = create_parser(args, "foo bar \"/path/to/out put.txt\"");

        let output = parser.parse_positional().expect("Błąd parsowania: ");
        dbg!(&output);
        assert_eq!(output.get("foo").unwrap(), "foo");
        assert_eq!(output.get("bar").unwrap(), "bar");
        assert_eq!(output.get("output").unwrap(), "/path/to/out put.txt");
    }
    #[test]
    fn check_parse() {
        let args = vec![
            Argument::new("foo").argument_type(ArgumentType::Positional),
            Argument::new("bar").long("bar".to_string()),
            Argument::new("output").short('o'),
        ];
        let parser =
            create_parser(args, "--bar bar -o \"/path/to/out put.txt\" foo");

        let output = parser.parse().expect("Błąd parsowania: ");
        assert_eq!(output.get("foo").unwrap(), "foo");
        assert_eq!(output.get("bar").unwrap(), "bar");
        assert_eq!(output.get("output").unwrap(), "/path/to/out put.txt");
    }
    #[test]
    fn check_missing_required() {
        let args = vec![
            Argument::new("input")
                .long("input")
                .required(),
            Argument::new("output")
                .short('o'),
        ];

        let parser = create_parser(args, "");

        let result = parser.parse();

        assert!(matches!(
                result,
                Err(ArgError::MissingRequired(name)) if name == "input"
        ));
    }

    #[test]
    fn check_duplicate_names() {
        let args = vec![
            Argument::new("input"),
            Argument::new("input"),
        ];

        assert_eq!(
            Parser::validate_args(&args),
            Err(ConfigError::DuplicateName("input".into()))
        );
    }

    #[test]
    fn check_duplicate_short() {
        let args = vec![
            Argument::new("input").short('i'),
            Argument::new("output").short('i'),
        ];

        assert_eq!(
            Parser::validate_args(&args),
            Err(ConfigError::DuplicateShort('i'))
        );
    }

    #[test]
    fn check_duplicate_long() {
        let args = vec![
            Argument::new("input").long("file"),
            Argument::new("output").long("file"),
        ];

        assert_eq!(
            Parser::validate_args(&args),
            Err(ConfigError::DuplicateLong("file".into()))
        );
    }
    #[test]
    fn check_valid_arguments() {
        let args = vec![
            Argument::new("input").short('i').long("input"),
            Argument::new("output").short('o').long("output"),
            Argument::new("verbose").short('v'),
        ];

        assert_eq!(Parser::validate_args(&args), Ok(()));
    }
}
