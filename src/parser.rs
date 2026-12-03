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
mod tests;
