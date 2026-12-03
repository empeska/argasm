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

