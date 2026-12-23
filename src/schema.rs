use serde_json::Value;

use crate::classify::object_type;
use crate::issue::{Issue, SCHEMA_VERSION};

const KNOWN_TYPES: &[&str] = &[
    "schema", "status", "section", "step", "list", "table", "kv", "text", "error", "summary",
];

/// Validate one JSON object against schema 0.1, selecting the definition by `type`.
pub fn validate_event(
    value: &Value,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer_schema: bool,
) -> Vec<Issue> {
    let mut issues = Vec::new();
    let Some(obj) = value.as_object() else {
        issues.push(Issue::new(
            line,
            stream,
            "not_object",
            None,
            "JSON だがオブジェクトではありません",
            "1行に1つの JSON オブジェクトを出してください",
            Some(raw),
        ));
        return issues;
    };

    let Some(ty) = object_type(value) else {
        if value.get("type").is_some() {
            issues.push(Issue::new(
                line,
                stream,
                "wrong_type",
                Some("/type"),
                "type は文字列である必要があります",
                "type にイベント名の文字列を入れてください",
                Some(raw),
            ));
        } else {
            issues.push(Issue::new(
                line,
                stream,
                "missing_type",
                Some("/type"),
                "type がありません",
                "各イベントに \"type\" を付けてください",
                Some(raw),
            ));
        }
        return issues;
    };

    if !KNOWN_TYPES.contains(&ty) {
        let code = if newer_schema {
            "newer_schema"
        } else {
            "unknown_type"
        };
        issues.push(Issue::new(
            line,
            stream,
            code,
            Some("/type"),
            format!("未知の type \"{ty}\" です"),
            "type は schema / status / section / step / list / table / kv / text / error / summary のいずれかにしてください",
            Some(raw),
        ));
        return issues;
    }

    match ty {
        "schema" => check_schema(obj, line, stream, raw, newer_schema, &mut issues),
        "status" => check_status(obj, line, stream, raw, newer_schema, &mut issues),
        "section" => check_section(obj, line, stream, raw, newer_schema, &mut issues),
        "step" => check_step(obj, line, stream, raw, newer_schema, &mut issues),
        "list" => check_list(obj, line, stream, raw, newer_schema, &mut issues),
        "table" => check_table(obj, line, stream, raw, newer_schema, &mut issues),
        "kv" => check_kv(obj, line, stream, raw, newer_schema, &mut issues),
        "text" => check_text(obj, line, stream, raw, newer_schema, &mut issues),
        "error" => check_error(obj, line, stream, raw, newer_schema, &mut issues),
        "summary" => check_summary(obj, line, stream, raw, newer_schema, &mut issues),
        _ => {}
    }
    issues
}

fn check_schema(
    obj: &serde_json::Map<String, Value>,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    require_string(obj, "version", false, line, stream, raw, issues);
    if let Some(Value::String(v)) = obj.get("version") {
        if !version_pattern(v) {
            issues.push(Issue::new(
                line,
                stream,
                "wrong_type",
                Some("/version"),
                format!("version の値 \"{v}\" は \"数字.数字\" の形式ではありません"),
                "version は \"0.1\" のように書いてください",
                Some(raw),
            ));
        }
    }
    unknown_fields(obj, &["type", "version"], line, stream, raw, newer, issues);
}

fn check_status(
    obj: &serde_json::Map<String, Value>,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    require_enum(
        obj,
        "level",
        &["info", "success", "warn", "error", "debug"],
        line,
        stream,
        raw,
        issues,
        "level は info / success / warn / error / debug のいずれかにしてください",
    );
    require_string(obj, "message", true, line, stream, raw, issues);
    unknown_fields(
        obj,
        &["type", "level", "message"],
        line,
        stream,
        raw,
        newer,
        issues,
    );
}

fn check_section(
    obj: &serde_json::Map<String, Value>,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    require_string(obj, "title", true, line, stream, raw, issues);
    unknown_fields(obj, &["type", "title"], line, stream, raw, newer, issues);
}

fn check_step(
    obj: &serde_json::Map<String, Value>,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    require_string(obj, "id", true, line, stream, raw, issues);
    require_enum(
        obj,
        "state",
        &["start", "progress", "done"],
        line,
        stream,
        raw,
        issues,
        "state は start / progress / done のいずれかにしてください",
    );
    optional_string(obj, "message", line, stream, raw, issues);
    optional_number(obj, "current", true, line, stream, raw, issues);
    optional_number_exclusive_min0(obj, "total", line, stream, raw, issues);
    if obj.contains_key("status") {
        require_enum(
            obj,
            "status",
            &["success", "failed", "skipped"],
            line,
            stream,
            raw,
            issues,
            "status は success / failed / skipped のいずれかにしてください",
        );
    }
    optional_integer_min0(obj, "duration_ms", line, stream, raw, issues);
    if obj.get("state").and_then(Value::as_str) == Some("done") && !obj.contains_key("status") {
        issues.push(Issue::new(
            line,
            stream,
            "missing_required",
            Some("/status"),
            "step の done に必須の status がありません",
            "\"status\" に success / failed / skipped のいずれかを追加してください",
            Some(raw),
        ));
    }
    unknown_fields(
        obj,
        &[
            "type",
            "id",
            "state",
            "message",
            "current",
            "total",
            "status",
            "duration_ms",
        ],
        line,
        stream,
        raw,
        newer,
        issues,
    );
}

fn check_list(
    obj: &serde_json::Map<String, Value>,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    match obj.get("items") {
        None => issues.push(missing(line, stream, raw, "list", "items")),
        Some(Value::Array(items)) => {
            for (i, item) in items.iter().enumerate() {
                if !item.is_string() {
                    issues.push(Issue::new(
                        line,
                        stream,
                        "wrong_type",
                        Some(&format!("/items/{i}")),
                        "items の要素は文字列である必要があります",
                        "items の各要素を文字列にしてください",
                        Some(raw),
                    ));
                }
            }
        }
        Some(_) => issues.push(wrong_type(
            line,
            stream,
            raw,
            "/items",
            "items は配列である必要があります",
            "\"items\" に文字列の配列を入れてください",
        )),
    }
    if let Some(v) = obj.get("ordered") {
        if !v.is_boolean() {
            issues.push(wrong_type(
                line,
                stream,
                raw,
                "/ordered",
                "ordered は真偽値である必要があります",
                "\"ordered\" を true または false にしてください",
            ));
        }
    }
    unknown_fields(
        obj,
        &["type", "items", "ordered"],
        line,
        stream,
        raw,
        newer,
        issues,
    );
}

fn check_table(
    obj: &serde_json::Map<String, Value>,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    match obj.get("columns") {
        None => issues.push(missing(line, stream, raw, "table", "columns")),
        Some(Value::Array(cols)) => {
            if cols.is_empty() {
                issues.push(Issue::new(
                    line,
                    stream,
                    "wrong_type",
                    Some("/columns"),
                    "columns は1つ以上必要です",
                    "\"columns\" に列名を1つ以上入れてください",
                    Some(raw),
                ));
            }
            for (i, col) in cols.iter().enumerate() {
                if !col.is_string() {
                    issues.push(wrong_type(
                        line,
                        stream,
                        raw,
                        &format!("/columns/{i}"),
                        "columns の要素は文字列である必要があります",
                        "列名を文字列にしてください",
                    ));
                }
            }
        }
        Some(_) => issues.push(wrong_type(
            line,
            stream,
            raw,
            "/columns",
            "columns は配列である必要があります",
            "\"columns\" に文字列の配列を入れてください",
        )),
    }
    match obj.get("rows") {
        None => issues.push(missing(line, stream, raw, "table", "rows")),
        Some(Value::Array(rows)) => {
            for (i, row) in rows.iter().enumerate() {
                match row {
                    Value::Array(cells) => {
                        for (j, cell) in cells.iter().enumerate() {
                            if !cell.is_string() {
                                issues.push(wrong_type(
                                    line,
                                    stream,
                                    raw,
                                    &format!("/rows/{i}/{j}"),
                                    "表のセルは文字列である必要があります",
                                    "各セルを文字列にしてください",
                                ));
                            }
                        }
                    }
                    _ => issues.push(wrong_type(
                        line,
                        stream,
                        raw,
                        &format!("/rows/{i}"),
                        "rows の各要素は配列である必要があります",
                        "各行を文字列の配列にしてください",
                    )),
                }
            }
        }
        Some(_) => issues.push(wrong_type(
            line,
            stream,
            raw,
            "/rows",
            "rows は配列である必要があります",
            "\"rows\" に行の配列を入れてください",
        )),
    }
    unknown_fields(
        obj,
        &["type", "columns", "rows"],
        line,
        stream,
        raw,
        newer,
        issues,
    );
}

fn check_kv(
    obj: &serde_json::Map<String, Value>,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    match obj.get("items") {
        None => issues.push(missing(line, stream, raw, "kv", "items")),
        Some(Value::Array(items)) => {
            for (i, item) in items.iter().enumerate() {
                match item.as_object() {
                    None => issues.push(wrong_type(
                        line,
                        stream,
                        raw,
                        &format!("/items/{i}"),
                        "kv の items の要素はオブジェクトである必要があります",
                        "各項目を {\"key\":\"...\",\"value\":\"...\"} にしてください",
                    )),
                    Some(map) => {
                        match map.get("key") {
                            None => issues.push(Issue::new(
                                line,
                                stream,
                                "missing_required",
                                Some(&format!("/items/{i}/key")),
                                "kv の項目に必須の key がありません",
                                "\"key\" に項目名を追加してください",
                                Some(raw),
                            )),
                            Some(Value::String(s)) if s.is_empty() => issues.push(Issue::new(
                                line,
                                stream,
                                "wrong_type",
                                Some(&format!("/items/{i}/key")),
                                "key は空でない文字列である必要があります",
                                "\"key\" に1文字以上の名前を入れてください",
                                Some(raw),
                            )),
                            Some(Value::String(_)) => {}
                            Some(_) => issues.push(wrong_type(
                                line,
                                stream,
                                raw,
                                &format!("/items/{i}/key"),
                                "key は文字列である必要があります",
                                "\"key\" を文字列にしてください",
                            )),
                        }
                        match map.get("value") {
                            None => issues.push(Issue::new(
                                line,
                                stream,
                                "missing_required",
                                Some(&format!("/items/{i}/value")),
                                "kv の項目に必須の value がありません",
                                "\"value\" に値を追加してください",
                                Some(raw),
                            )),
                            Some(Value::String(_)) => {}
                            Some(_) => issues.push(wrong_type(
                                line,
                                stream,
                                raw,
                                &format!("/items/{i}/value"),
                                "value は文字列である必要があります",
                                "\"value\" を文字列にしてください",
                            )),
                        }
                        for key in map.keys() {
                            if key != "key" && key != "value" {
                                let code = if newer {
                                    "newer_schema"
                                } else {
                                    "unknown_field"
                                };
                                issues.push(Issue::new(
                                    line,
                                    stream,
                                    code,
                                    Some(&format!("/items/{i}/{key}")),
                                    format!("定義していないキー \"{key}\" があります"),
                                    format!("\"{key}\" を削除するか、スキーマにあるキー名に直してください"),
                                    Some(raw),
                                ));
                            }
                        }
                    }
                }
            }
        }
        Some(_) => issues.push(wrong_type(
            line,
            stream,
            raw,
            "/items",
            "items は配列である必要があります",
            "\"items\" に {\"key\",\"value\"} の配列を入れてください",
        )),
    }
    unknown_fields(obj, &["type", "items"], line, stream, raw, newer, issues);
}

fn check_text(
    obj: &serde_json::Map<String, Value>,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    require_string(obj, "text", false, line, stream, raw, issues);
    if obj.contains_key("source") {
        require_enum(
            obj,
            "source",
            &["stdout", "stderr"],
            line,
            stream,
            raw,
            issues,
            "source は stdout / stderr のいずれかにしてください",
        );
    }
    unknown_fields(
        obj,
        &["type", "text", "source"],
        line,
        stream,
        raw,
        newer,
        issues,
    );
}

fn check_error(
    obj: &serde_json::Map<String, Value>,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    require_string(obj, "message", true, line, stream, raw, issues);
    optional_string(obj, "cause", line, stream, raw, issues);
    optional_string(obj, "next_action", line, stream, raw, issues);
    optional_string(obj, "location", line, stream, raw, issues);
    unknown_fields(
        obj,
        &["type", "message", "cause", "next_action", "location"],
        line,
        stream,
        raw,
        newer,
        issues,
    );
}

fn check_summary(
    obj: &serde_json::Map<String, Value>,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    require_enum(
        obj,
        "status",
        &["success", "failed"],
        line,
        stream,
        raw,
        issues,
        "status は success / failed のいずれかにしてください",
    );
    optional_string(obj, "message", line, stream, raw, issues);
    if obj.get("status").and_then(Value::as_str) == Some("failed") {
        require_string(obj, "cause", true, line, stream, raw, issues);
        require_string(obj, "next_action", true, line, stream, raw, issues);
        if !obj.contains_key("cause") || !obj.contains_key("next_action") {
            // require_string already reported missing fields; add the combined hint used in the spec mockup
            // only when both are absent, as an extra? Spec mockup combines them. Keep field-level issues.
        }
    } else {
        if obj.contains_key("cause") {
            require_string(obj, "cause", true, line, stream, raw, issues);
        }
        if obj.contains_key("next_action") {
            require_string(obj, "next_action", true, line, stream, raw, issues);
        }
    }
    if let Some(counts) = obj.get("counts") {
        match counts.as_object() {
            None => issues.push(wrong_type(
                line,
                stream,
                raw,
                "/counts",
                "counts はオブジェクトである必要があります",
                "\"counts\" を {\"success\":0,\"failed\":0} のようなオブジェクトにしてください",
            )),
            Some(map) => {
                for key in ["success", "failed", "skipped"] {
                    if let Some(v) = map.get(key) {
                        if !is_nonneg_integer(v) {
                            issues.push(wrong_type(
                                line,
                                stream,
                                raw,
                                &format!("/counts/{key}"),
                                format!("counts.{key} は 0 以上の整数である必要があります"),
                                format!("\"{key}\" に 0 以上の整数を入れてください"),
                            ));
                        }
                    }
                }
                for key in map.keys() {
                    if key != "success" && key != "failed" && key != "skipped" {
                        let code = if newer {
                            "newer_schema"
                        } else {
                            "unknown_field"
                        };
                        issues.push(Issue::new(
                            line,
                            stream,
                            code,
                            Some(&format!("/counts/{key}")),
                            format!("定義していないキー \"{key}\" があります"),
                            format!("\"{key}\" を削除してください"),
                            Some(raw),
                        ));
                    }
                }
            }
        }
    }
    unknown_fields(
        obj,
        &[
            "type",
            "status",
            "message",
            "cause",
            "next_action",
            "counts",
        ],
        line,
        stream,
        raw,
        newer,
        issues,
    );
}

fn require_string(
    obj: &serde_json::Map<String, Value>,
    key: &str,
    non_empty: bool,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    issues: &mut Vec<Issue>,
) {
    match obj.get(key) {
        None => issues.push(Issue::new(
            line,
            stream,
            "missing_required",
            Some(&format!("/{key}")),
            format!(
                "{} に必須の {key} がありません",
                obj.get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("イベント")
            ),
            format!("\"{key}\" に文字列を追加してください"),
            Some(raw),
        )),
        Some(Value::String(s)) => {
            if non_empty && s.is_empty() {
                issues.push(Issue::new(
                    line,
                    stream,
                    "wrong_type",
                    Some(&format!("/{key}")),
                    format!("{key} は空でない文字列である必要があります"),
                    format!("\"{key}\" に1文字以上の文字列を入れてください"),
                    Some(raw),
                ));
            }
        }
        Some(_) => issues.push(wrong_type(
            line,
            stream,
            raw,
            &format!("/{key}"),
            format!("{key} は文字列である必要があります"),
            format!("\"{key}\" を文字列にしてください"),
        )),
    }
}

fn optional_string(
    obj: &serde_json::Map<String, Value>,
    key: &str,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    issues: &mut Vec<Issue>,
) {
    if let Some(v) = obj.get(key) {
        if !v.is_string() {
            issues.push(wrong_type(
                line,
                stream,
                raw,
                &format!("/{key}"),
                format!("{key} は文字列である必要があります"),
                format!("\"{key}\" を文字列にしてください"),
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn require_enum(
    obj: &serde_json::Map<String, Value>,
    key: &str,
    allowed: &[&str],
    line: Option<usize>,
    stream: &str,
    raw: &str,
    issues: &mut Vec<Issue>,
    fix: &str,
) {
    match obj.get(key) {
        None => issues.push(Issue::new(
            line,
            stream,
            "missing_required",
            Some(&format!("/{key}")),
            format!(
                "{} に必須の {key} がありません",
                obj.get("type")
                    .and_then(Value::as_str)
                    .unwrap_or("イベント")
            ),
            format!("\"{key}\" を追加してください"),
            Some(raw),
        )),
        Some(Value::String(s)) => {
            if !allowed.contains(&s.as_str()) {
                issues.push(Issue::new(
                    line,
                    stream,
                    "invalid_enum",
                    Some(&format!("/{key}")),
                    format!("{key} の値 \"{s}\" は許されていません"),
                    fix,
                    Some(raw),
                ));
            }
        }
        Some(_) => issues.push(wrong_type(
            line,
            stream,
            raw,
            &format!("/{key}"),
            format!("{key} は文字列である必要があります"),
            format!("\"{key}\" を文字列にしてください"),
        )),
    }
}

fn optional_number(
    obj: &serde_json::Map<String, Value>,
    key: &str,
    min0: bool,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    issues: &mut Vec<Issue>,
) {
    if let Some(v) = obj.get(key) {
        match v.as_f64() {
            Some(n) if !min0 || n >= 0.0 => {}
            Some(_) => issues.push(wrong_type(
                line,
                stream,
                raw,
                &format!("/{key}"),
                format!("{key} は 0 以上の数値である必要があります"),
                format!("\"{key}\" に 0 以上の数値を入れてください"),
            )),
            None => issues.push(wrong_type(
                line,
                stream,
                raw,
                &format!("/{key}"),
                format!("{key} は数値である必要があります"),
                format!("\"{key}\" を数値にしてください"),
            )),
        }
    }
}

fn optional_number_exclusive_min0(
    obj: &serde_json::Map<String, Value>,
    key: &str,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    issues: &mut Vec<Issue>,
) {
    if let Some(v) = obj.get(key) {
        match v.as_f64() {
            Some(n) if n > 0.0 => {}
            Some(_) => issues.push(wrong_type(
                line,
                stream,
                raw,
                &format!("/{key}"),
                format!("{key} は 0 より大きい数値である必要があります"),
                format!("\"{key}\" に 0 より大きい数値を入れてください"),
            )),
            None => issues.push(wrong_type(
                line,
                stream,
                raw,
                &format!("/{key}"),
                format!("{key} は数値である必要があります"),
                format!("\"{key}\" を数値にしてください"),
            )),
        }
    }
}

fn optional_integer_min0(
    obj: &serde_json::Map<String, Value>,
    key: &str,
    line: Option<usize>,
    stream: &str,
    raw: &str,
    issues: &mut Vec<Issue>,
) {
    if let Some(v) = obj.get(key) {
        if !is_nonneg_integer(v) {
            issues.push(wrong_type(
                line,
                stream,
                raw,
                &format!("/{key}"),
                format!("{key} は 0 以上の整数である必要があります"),
                format!("\"{key}\" に 0 以上の整数を入れてください"),
            ));
        }
    }
}

fn unknown_fields(
    obj: &serde_json::Map<String, Value>,
    allowed: &[&str],
    line: Option<usize>,
    stream: &str,
    raw: &str,
    newer: bool,
    issues: &mut Vec<Issue>,
) {
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            let code = if newer {
                "newer_schema"
            } else {
                "unknown_field"
            };
            issues.push(Issue::new(
                line,
                stream,
                code,
                Some(&format!("/{key}")),
                format!("定義していないキー \"{key}\" があります"),
                format!("\"{key}\" を削除するか、スキーマにあるキー名に直してください"),
                Some(raw),
            ));
        }
    }
}

fn missing(line: Option<usize>, stream: &str, raw: &str, ty: &str, key: &str) -> Issue {
    Issue::new(
        line,
        stream,
        "missing_required",
        Some(&format!("/{key}")),
        format!("{ty} に必須の {key} がありません"),
        format!("\"{key}\" を追加してください"),
        Some(raw),
    )
}

fn wrong_type(
    line: Option<usize>,
    stream: &str,
    raw: &str,
    path: &str,
    message: impl Into<String>,
    fix: impl Into<String>,
) -> Issue {
    Issue::new(
        line,
        stream,
        "wrong_type",
        Some(path),
        message,
        fix,
        Some(raw),
    )
}

fn is_nonneg_integer(v: &Value) -> bool {
    match v {
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i >= 0
            } else if let Some(u) = n.as_u64() {
                let _ = u;
                true
            } else if let Some(f) = n.as_f64() {
                f >= 0.0 && f.fract() == 0.0
            } else {
                false
            }
        }
        _ => false,
    }
}

fn version_pattern(v: &str) -> bool {
    let mut parts = v.split('.');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(a), Some(b), None) => {
            !a.is_empty()
                && !b.is_empty()
                && a.chars().all(|c| c.is_ascii_digit())
                && b.chars().all(|c| c.is_ascii_digit())
        }
        _ => false,
    }
}

pub fn parse_version(v: &str) -> Option<(u64, u64)> {
    let mut parts = v.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor))
}

pub fn is_newer_than_tool(version: &str) -> bool {
    match (parse_version(version), parse_version(SCHEMA_VERSION)) {
        (Some(out), Some(tool)) => out > tool,
        _ => false,
    }
}

/// True when the object can be drawn as its declared type.
/// Unknown fields are ignored. A failed summary missing cause/next_action is
/// still drawn, matching the design mockup; other schema violations stay raw.
pub fn is_renderable(value: &Value) -> bool {
    let issues = validate_event(value, None, "stdout", "", false);
    is_renderable_with_issues(value, &issues)
}

/// Same rule as [`is_renderable`], reusing issues already produced for warnings.
pub fn is_renderable_with_issues(value: &Value, issues: &[crate::issue::Issue]) -> bool {
    let Some(ty) = value.get("type").and_then(Value::as_str) else {
        return false;
    };
    let serious: Vec<_> = issues
        .iter()
        .filter(|i| i.code != "unknown_field" && i.code != "newer_schema")
        .collect();
    if serious.is_empty() {
        return true;
    }
    if ty == "summary" {
        let status_ok = matches!(
            value.get("status").and_then(Value::as_str),
            Some("success") | Some("failed")
        );
        let only_failed_fields = serious.iter().all(|i| {
            i.code == "missing_required"
                && matches!(i.path.as_deref(), Some("/cause") | Some("/next_action"))
        });
        return status_ok && only_failed_fields;
    }
    false
}
