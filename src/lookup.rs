use std::collections::HashMap;

use crate::toml::Value;

pub fn resolve<'a>(
    table: &'a HashMap<String, Value>,
    path: &str,
) -> Result<Option<&'a Value>, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("key path is empty".to_string());
    }
    let mut segments: Vec<&str> = Vec::new();
    for segment in trimmed.split('.') {
        let part = segment.trim();
        if part.is_empty() {
            return Err(format!("key path has an empty segment: {}", path));
        }
        segments.push(part);
    }
    Ok(table.get(&segments.join(".")))
}

pub fn sorted_keys(table: &HashMap<String, Value>) -> Vec<&String> {
    let mut keys: Vec<&String> = table.keys().collect();
    keys.sort();
    keys
}

pub fn render(value: &Value) -> String {
    match value {
        Value::Str(text) => format!("\"{}\"", text),
        Value::Int(number) => number.to_string(),
        Value::Float(number) => number.to_string(),
        Value::Bool(flag) => flag.to_string(),
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(render).collect();
            format!("[{}]", parts.join(", "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::toml::parse;

    #[test]
    fn resolves_a_nested_key() {
        let table = parse("[package]\nname = \"tomread\"\n").unwrap();
        let found = resolve(&table, "package.name").unwrap();
        assert_eq!(found.map(render), Some("\"tomread\"".to_string()));
    }

    #[test]
    fn rejects_empty_segments() {
        let table = parse("a = 1\n").unwrap();
        assert!(resolve(&table, "a..b").is_err());
        assert!(resolve(&table, "a.c").unwrap().is_none());
    }

    #[test]
    fn renders_arrays() {
        let table = parse("ports = [80, 443]\n").unwrap();
        assert_eq!(render(table.get("ports").unwrap()), "[80, 443]");
    }

    #[test]
    fn renders_nested_arrays() {
        let table = parse("matrix = [[1, 2], [3]]\n").unwrap();
        assert_eq!(render(table.get("matrix").unwrap()), "[[1, 2], [3]]");
    }
}
