#[derive(Debug, PartialEq)]
pub enum Command {
    Read { file: String, key: String, type_only: bool },
    List { file: String },
    Help,
}

pub fn parse(args: &[String]) -> Result<Command, String> {
    if args.is_empty() {
        return Err("missing arguments".to_string());
    }
    let mut file: Option<String> = None;
    let mut key: Option<String> = None;
    let mut type_only = false;
    let mut list = false;

    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "--type-only" => type_only = true,
            "--list" => list = true,
            other if other.starts_with('-') => {
                return Err(format!("unknown flag: {}", other));
            }
            other => {
                if file.is_none() {
                    file = Some(other.to_string());
                } else if key.is_none() {
                    key = Some(other.to_string());
                } else {
                    return Err(format!("unexpected argument: {}", other));
                }
            }
        }
    }

    let file = file.ok_or_else(|| "missing file argument".to_string())?;
    if list {
        return Ok(Command::List { file });
    }
    let key = key.ok_or_else(|| "missing key argument".to_string())?;
    Ok(Command::Read { file, key, type_only })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn reads_file_and_key() {
        assert_eq!(
            parse(&args(&["Cargo.toml", "package.name"])).unwrap(),
            Command::Read {
                file: "Cargo.toml".to_string(),
                key: "package.name".to_string(),
                type_only: false,
            }
        );
    }

    #[test]
    fn needs_a_key_unless_listing() {
        assert!(parse(&args(&["a.toml"])).is_err());
        assert_eq!(
            parse(&args(&["a.toml", "--list"])).unwrap(),
            Command::List { file: "a.toml".to_string() }
        );
    }
}
