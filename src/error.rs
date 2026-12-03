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

