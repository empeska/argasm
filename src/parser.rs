use std::collections::HashMap;

use crate::{Argument, ParsedArgs};

#[derive(Debug, PartialEq)]
pub enum ArgError {
    MissingArgument(String),
    ParseError { argument: String, details: String },
}

impl std::fmt::Display for ArgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgError::MissingArgument(name) => {
                write!(f, "Required argument not found: '{}'", name)
            }
            ArgError::ParseError { argument, details } => {
                write!(f, "Parsing argument error '{}': {}", argument, details)
            }
        }
    }
}

impl std::error::Error for ArgError {}

pub struct Parser {
    args: Vec<Argument>,
    raw_args: Vec<String>,
}

impl Parser {
    pub fn new(args: Vec<Argument>) -> Self {
        Self {
            args,
            raw_args: std::env::args().skip(1).collect(),
        }
    }
    pub fn parse(&self) -> Result<ParsedArgs, ArgError> {
        let mut parsed_args: HashMap<String, String> = HashMap::new();
        parsed_args.extend(self.parse_short()?);
        parsed_args.extend(self.parse_long()?);
        parsed_args.extend(self.parse_positional()?);

        Ok(ParsedArgs::new(parsed_args))
    }
    fn parse_short(&self) -> Result<HashMap<String, String>, ArgError> {
        unimplemented!()
    }
    fn parse_long(&self) -> Result<HashMap<String, String>, ArgError> {
        unimplemented!()
    }
    fn parse_positional(&self) -> Result<HashMap<String, String>, ArgError> {
        unimplemented!()
    }
}
