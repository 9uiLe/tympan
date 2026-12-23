//! Typed schema 0.1 events used by the renderer.
//! Validation still inspects `serde_json::Value` so it can report every field
//! error; once a line is renderable it is lifted into this enum so the
//! renderer cannot see illegal shapes. Fields borrow from the parsed value.

use serde_json::Value;

use crate::classify::object_type;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusLevel {
    Info,
    Success,
    Warn,
    Error,
    Debug,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Start,
    Progress,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepStatus {
    Success,
    Failed,
    Skipped,
}

#[derive(Clone, Debug)]
pub enum Event<'a> {
    Schema,
    Status {
        level: StatusLevel,
        message: &'a str,
    },
    Section {
        title: &'a str,
    },
    Step {
        id: &'a str,
        state: StepState,
        message: &'a str,
        current: Option<f64>,
        total: Option<f64>,
        status: StepStatus,
        duration_ms: Option<u64>,
    },
    List {
        ordered: bool,
        items: Vec<&'a str>,
    },
    Table {
        columns: Vec<&'a str>,
        rows: Vec<Vec<&'a str>>,
    },
    Kv {
        items: Vec<(&'a str, &'a str)>,
    },
    Text {
        text: &'a str,
    },
    Error {
        message: &'a str,
        location: Option<&'a str>,
        cause: Option<&'a str>,
        next_action: Option<&'a str>,
    },
    Summary {
        failed: bool,
        message: Option<&'a str>,
        cause: Option<&'a str>,
        next_action: Option<&'a str>,
        counts: Vec<(&'static str, u64)>,
    },
}

impl<'a> Event<'a> {
    /// Lift a renderable object. Unknown fields are ignored, matching the
    /// previous renderer. Returns `None` only if the shape is not drawable.
    pub fn from_renderable(value: &'a Value) -> Option<Self> {
        match object_type(value)? {
            "schema" => Some(Event::Schema),
            "status" => Some(Event::Status {
                level: match value.get("level").and_then(Value::as_str).unwrap_or("info") {
                    "success" => StatusLevel::Success,
                    "warn" => StatusLevel::Warn,
                    "error" => StatusLevel::Error,
                    "debug" => StatusLevel::Debug,
                    _ => StatusLevel::Info,
                },
                message: value.get("message").and_then(Value::as_str).unwrap_or(""),
            }),
            "section" => Some(Event::Section {
                title: value.get("title").and_then(Value::as_str).unwrap_or(""),
            }),
            "step" => Some(Event::Step {
                id: value.get("id").and_then(Value::as_str).unwrap_or(""),
                state: match value.get("state").and_then(Value::as_str).unwrap_or("") {
                    "progress" => StepState::Progress,
                    "done" => StepState::Done,
                    _ => StepState::Start,
                },
                message: value.get("message").and_then(Value::as_str).unwrap_or(""),
                current: value.get("current").and_then(Value::as_f64),
                total: value.get("total").and_then(Value::as_f64),
                status: match value
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("success")
                {
                    "failed" => StepStatus::Failed,
                    "skipped" => StepStatus::Skipped,
                    _ => StepStatus::Success,
                },
                duration_ms: value.get("duration_ms").and_then(Value::as_u64),
            }),
            "list" => {
                let items = value
                    .get("items")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().map(|v| v.as_str().unwrap_or("")).collect())
                    .unwrap_or_default();
                Some(Event::List {
                    ordered: value
                        .get("ordered")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    items,
                })
            }
            "table" => {
                let columns = value
                    .get("columns")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().map(|v| v.as_str().unwrap_or("")).collect())
                    .unwrap_or_default();
                let rows = value
                    .get("rows")
                    .and_then(Value::as_array)
                    .map(|a| {
                        a.iter()
                            .map(|row| {
                                row.as_array()
                                    .map(|cells| {
                                        cells.iter().map(|c| c.as_str().unwrap_or("")).collect()
                                    })
                                    .unwrap_or_default()
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                Some(Event::Table { columns, rows })
            }
            "kv" => {
                let items = value
                    .get("items")
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|item| {
                                let key = item.get("key")?.as_str()?;
                                let val = item.get("value")?.as_str()?;
                                Some((key, val))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                Some(Event::Kv { items })
            }
            "text" => Some(Event::Text {
                text: value.get("text").and_then(Value::as_str).unwrap_or(""),
            }),
            "error" => Some(Event::Error {
                message: value.get("message").and_then(Value::as_str).unwrap_or(""),
                location: value.get("location").and_then(Value::as_str),
                cause: value.get("cause").and_then(Value::as_str),
                next_action: value.get("next_action").and_then(Value::as_str),
            }),
            "summary" => {
                let status = value
                    .get("status")
                    .and_then(Value::as_str)
                    .unwrap_or("success");
                let mut counts = Vec::new();
                if let Some(map) = value.get("counts").and_then(Value::as_object) {
                    for key in ["success", "failed", "skipped"] {
                        if let Some(n) = map.get(key).and_then(Value::as_u64) {
                            counts.push((key, n));
                        }
                    }
                }
                Some(Event::Summary {
                    failed: status == "failed",
                    message: value.get("message").and_then(Value::as_str),
                    cause: value.get("cause").and_then(Value::as_str),
                    next_action: value.get("next_action").and_then(Value::as_str),
                    counts,
                })
            }
            _ => None,
        }
    }
}
