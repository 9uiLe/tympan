use serde_json::Value;

#[derive(Debug, Clone)]
pub enum LineKind {
    Empty,
    JsonObject(Value),
    JsonOther,
    InvalidJson,
    PlainText,
}

/// Classify one NDJSON / text line according to the v6 spec (section 2.5).
pub fn classify_line(line: &str) -> LineKind {
    if line.is_empty() {
        return LineKind::Empty;
    }
    match serde_json::from_str::<Value>(line) {
        Ok(value @ Value::Object(_)) => LineKind::JsonObject(value),
        Ok(_) => LineKind::JsonOther,
        Err(_) => {
            let trimmed = line.trim_start();
            if trimmed.starts_with('{') {
                LineKind::InvalidJson
            } else {
                LineKind::PlainText
            }
        }
    }
}

pub fn object_type(value: &Value) -> Option<&str> {
    value.get("type").and_then(Value::as_str)
}
