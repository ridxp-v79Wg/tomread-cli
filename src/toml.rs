use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
    Array(Vec<Value>),
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Str(_) => "string",
            Value::Int(_) => "integer",
            Value::Float(_) => "float",
            Value::Bool(_) => "boolean",
            Value::Array(_) => "array",
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl ParseError {
    fn new(line: usize, message: impl Into<String>) -> Self {
        ParseError { line, message: message.into() }
    }
}

pub type Table = HashMap<String, Value>;

pub fn parse(input: &str) -> Result<Table, ParseError> {
    let mut table = Table::new();
    let mut prefix: Vec<String> = Vec::new();

    for (index, raw) in input.lines().enumerate() {
        let line_no = index + 1;
        let line = strip_comment(raw).trim().to_string();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            if !line.ends_with(']') {
                return Err(ParseError::new(line_no, "table header is not closed"));
            }
            let inner = line[1..line.len() - 1].trim();
            if inner.is_empty() {
                return Err(ParseError::new(line_no, "table header has no name"));
            }
            prefix = inner.split('.').map(|part| part.trim().to_string()).collect();
            if prefix.iter().any(|part| part.is_empty()) {
                return Err(ParseError::new(line_no, "table header has an empty segment"));
            }
            continue;
        }
        let eq = line
            .find('=')
            .ok_or_else(|| ParseError::new(line_no, "missing ="))?;
        let key_part = line[..eq].trim();
        let value_part = line[eq + 1..].trim();
        if key_part.is_empty() {
            return Err(ParseError::new(line_no, "missing key"));
        }
        if value_part.is_empty() {
            return Err(ParseError::new(line_no, "missing value"));
        }
        let mut path = prefix.clone();
        for segment in key_part.split('.') {
            let part = segment.trim();
            if part.is_empty() {
                return Err(ParseError::new(line_no, "key has an empty segment"));
            }
            path.push(part.to_string());
        }
        let value = parse_value(value_part, line_no)?;
        table.insert(path.join("."), value);
    }

    Ok(table)
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            '#' if !in_string => return &line[..index],
            _ => {}
        }
    }
    line
}

fn parse_value(text: &str, line: usize) -> Result<Value, ParseError> {
    if text.starts_with('"') {
        return parse_string(text, line);
    }
    if text.starts_with('[') {
        return parse_array(text, line);
    }
    match text {
        "true" => Ok(Value::Bool(true)),
        "false" => Ok(Value::Bool(false)),
        _ => {
            if let Ok(number) = text.parse::<i64>() {
                return Ok(Value::Int(number));
            }
            if let Ok(number) = text.parse::<f64>() {
                return Ok(Value::Float(number));
            }
            Err(ParseError::new(line, format!("unsupported value: {}", text)))
        }
    }
}

fn parse_string(text: &str, line: usize) -> Result<Value, ParseError> {
    if text.len() < 2 || !text.ends_with('"') {
        return Err(ParseError::new(line, "string is not closed"));
    }
    let inner = &text[1..text.len() - 1];
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    return Err(ParseError::new(line, format!("unknown escape \\{}", other)))
                }
                None => return Err(ParseError::new(line, "string ends with a lone backslash")),
            },
            '"' => return Err(ParseError::new(line, "text after closing quote")),
            _ => out.push(ch),
        }
    }
    Ok(Value::Str(out))
}

fn parse_array(text: &str, line: usize) -> Result<Value, ParseError> {
    if !text.ends_with(']') {
        return Err(ParseError::new(line, "array is not closed"));
    }
    let inner = &text[1..text.len() - 1];
    let mut items = Vec::new();
    for piece in split_items(inner) {
        let part = piece.trim();
        if part.is_empty() {
            continue;
        }
        items.push(parse_value(part, line)?);
    }
    Ok(Value::Array(items))
}

fn split_items(inner: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    let mut in_string = false;
    let mut escaped = false;
    let mut depth = 0;
    for (index, ch) in inner.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            '[' if !in_string => depth += 1,
            ']' if !in_string => depth -= 1,
            ',' if !in_string && depth == 0 => {
                pieces.push(&inner[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    pieces.push(&inner[start..]);
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_dotted_keys_under_a_table() {
        let table = parse("[package]\nname = \"tomread\"\nedition = \"2021\"\n").unwrap();
        assert_eq!(table.get("package.name"), Some(&Value::Str("tomread".to_string())));
        assert_eq!(table.get("package.edition").unwrap().type_name(), "string");
    }

    #[test]
    fn keeps_hash_inside_strings() {
        let table = parse("note = \"a # b\" # trailing\n").unwrap();
        assert_eq!(table.get("note"), Some(&Value::Str("a # b".to_string())));
    }

    #[test]
    fn parses_numbers_booleans_and_arrays() {
        let table = parse("count = -3\nratio = 0.5\nlive = true\nports = [80, 443]\n").unwrap();
        assert_eq!(table.get("count"), Some(&Value::Int(-3)));
        assert_eq!(table.get("ratio"), Some(&Value::Float(0.5)));
        assert_eq!(table.get("live"), Some(&Value::Bool(true)));
        assert_eq!(
            table.get("ports"),
            Some(&Value::Array(vec![Value::Int(80), Value::Int(443)]))
        );
    }

    #[test]
    fn reports_the_line_of_a_broken_entry() {
        let error = parse("ok = 1\nbroken\n").unwrap_err();
        assert_eq!(error.line, 2);
    }
}
