use crate::Argument;

pub struct Parser {
    args: Argument,
    raw_args: Vec<String>,
}

impl Parser {
    fn new(args: Argument) -> Self {
        Self {
            args,
            raw_args: std::env::args().skip(1).collect(),
        }
    }
}
