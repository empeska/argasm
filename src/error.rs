use std::fmt::{ 
    Display,
    Result,
    Formatter,
};

#[derive(Debug, PartialEq)]
pub enum ArgError {
    MissingArgument(String),
    ParseError { 
        argument: String, 
        details: String
    },
}

impl Display for ArgError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::MissingArgument(name) => 
                write!(f, "Required argument not found: '{name}'"),
            
            Self::ParseError { argument, details } => 
                write!(f, "Parsing argument error '{argument}': {details}"),
            
        }
    }
}

impl std::error::Error for ArgError {}

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    DuplicateName(String),
    DuplicateShort(String),
    DuplicateLong(String),
}

impl Display for ConfigError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::DuplicateName(name) =>
                write!(f, "Duplicate argument name: '{name}'"),

            Self::DuplicateShort(short) =>
                write!(f, "Duplicate short option: '-{short}'"),

            Self::DuplicateLong(long) =>
                write!(f, "Duplicate long option: '--{long}'"),
            
        }
    }
}

impl std::error::Error for ConfigError {}
