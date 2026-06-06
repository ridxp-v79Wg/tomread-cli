# tomread-cli

Small Rust CLI I wrote to answer one question over and over: what is actually
inside this TOML file, and what type is it? Instead of opening a REPL or
grepping, point `tomread` at a file and a dotted key.

## What it does

- Parses a practical subset of TOML: bare keys, dotted keys, `[table]` headers,
  basic strings, integers, floats, booleans, and flat arrays.
- Flattens tables into dotted paths, so `[package]` plus `name` becomes
  `package.name`.
- Prints the value next to its type: `package.name = "tomread" (string)`.
- `--type-only` prints just the type name.
- `--list` dumps every key in sorted order.

## Usage

```sh
cargo run -- Cargo.toml package.name
cargo run -- Cargo.toml package.edition --type-only
cargo run -- --list Cargo.toml
```

Sample output:

```text
package.name = "tomread" (string)
string
```

## Edge cases

- Exit code 0 when the key is found, 1 when it is missing, 2 for bad usage or
  a parse failure.
- Comments are stripped, but a `#` inside a string survives.
- Inline tables, dates, quoted keys, and multi-line arrays are not supported;
  the parser reports the line number instead of guessing.
- Arrays render as `[80, 443]` and report the type `array`.

## Tests

```sh
cargo test
```

`src/cli.rs` reads the arguments, `src/toml.rs` parses, and `src/lookup.rs`
resolves paths and formats values.
