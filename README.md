# argasm

argasm is a small command-line argument parsing library for Rust. It supports flags, options and positional arguments, with both short and long forms. Arguments can be marked as required and configured with a builder-style API.

## Installation

Add `argasm` to your `Cargo.toml`:

```toml
[dependencies]
argasm = { git = "https://github.com/empeska/argasm" }
```

## Usage

```rust
use argasm::{
    Argument,
    Parser,
    argument::ArgumentType,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arguments = vec![
        Argument::new("verbose")
            .short('v')
            .long("verbose")
            .description("Enable verbose output")
            .argument_type(ArgumentType::Flag),

        Argument::new("output")
            .short('o')
            .long("output")
            .description("Output file")
            .required(),
    ];

    let parser = Parser::new(arguments)?;
    let parsed = parser.parse()?;

    if parsed.get("verbose") == Some("true") {
        println!("Verbose mode enabled");
    }

    if let Some(output) = parsed.get("output") {
        println!("Output file: {output}");
    }

    Ok(())
}
```

Example invocation:

```bash
cargo run -- --verbose --output result.txt
```

## Argument types

`argasm` currently supports three argument types:

| Type | Description |
|---|---|
| `Flag` | Boolean-style flag. Its value is `"true"` when present. |
| `Option` | Argument that expects a value. |
| `Positional` | Argument identified by its position in the command line. |

Import `ArgumentType` using:

```rust
use argasm::argument::ArgumentType;
```

## Argument configuration

Arguments are configured using a builder-style API:

```rust
Argument::new("config")
    .short('c')
    .long("config")
    .description("Path to configuration file")
    .required()
```

Available methods:

- `short(char)` – sets a short argument name.
- `long(impl Into<String>)` – sets a long argument name.
- `description(impl Into<String>)` – sets its description.
- `required()` – marks the argument as required.
- `argument_type(ArgumentType)` – sets its type.
- `default_value(impl Into<String>)` – sets a default value.

## Accessing parsed arguments

`ParsedArgs::get()` returns an optional reference to an argument value:

```rust
match parsed.get("output") {
    Some(value) => println!("Output: {value}"),
    None => println!("No output specified"),
}
```

## Error handling

The library exposes two error types:

- `ConfigError` – duplicate argument names, short names or long names.
- `ArgError` – missing required arguments and parsing errors.

Both implement `std::error::Error` and `Display`.

## License

This project is licensed under the [0BSD License](LICENSE).
