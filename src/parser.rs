use crate::Argument;

struct Parser {
    args: Argument,
}

impl Parser {
    fn new(args: Argument) -> Self {
        Self { args }
    }
}
