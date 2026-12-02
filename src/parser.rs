use crate::Argument;

pub struct Parser {
    args: Vec<Argument>,
    raw_args: Vec<String>,
}

impl Parser {
    fn new(args: Vec<Argument>) -> Self {
        Self {
            args,
            raw_args: std::env::args().skip(1).collect(),
        }
    }
}
