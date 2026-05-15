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
