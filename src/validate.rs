use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::classify::{classify_line, object_type, LineKind};
use crate::issue::{Issue, RESULT_VERSION, SCHEMA_VERSION};
use crate::lines::{normalize_read_line, Lines};
use crate::schema::{is_newer_than_tool, validate_event};

const READ_BUF: usize = 64 * 1024;

#[derive(Debug, Serialize)]
pub struct ValidationResult {
    #[serde(rename = "type")]
    pub type_: String,
    pub version: String,
    pub valid: bool,
    pub schema_version: Option<String>,
    pub lines: usize,
    pub errors: Vec<Issue>,
    pub warnings: Vec<Issue>,
}

#[derive(Debug)]
pub enum InputError {
    Stdout(io::Error),
    Stderr(io::Error),
}

pub fn read_input(path: Option<&Path>) -> io::Result<String> {
    match path {
        Some(p) if p.as_os_str() != "-" => std::fs::read_to_string(p),
        _ => {
            let mut buf = String::new();
            io::stdin().read_to_string(&mut buf)?;
            Ok(buf)
        }
    }
}

pub fn validate_streams(
    stdout_text: &str,
    stderr_text: Option<&str>,
    exit_code: Option<i32>,
) -> ValidationResult {
    let (schema_version, newer) = discover_schema_text(stdout_text);
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut schema_version = schema_version;
    let line_count = validate_stdout_iter(
        Lines::new(stdout_text),
        newer,
        exit_code,
        &mut errors,
        &mut warnings,
        &mut schema_version,
    );
    push_newer_warning(newer, schema_version.as_deref(), &mut warnings);
    if let Some(text) = stderr_text {
        validate_stderr_iter(Lines::new(text), newer, &mut errors, &mut warnings);
    }
    finish_result(schema_version, line_count, errors, warnings)
}

pub fn validate_paths(
    stdout_path: Option<&Path>,
    stderr_path: Option<&Path>,
    exit_code: i32,
) -> Result<ValidationResult, InputError> {
    match stdout_path {
        Some(p) if p.as_os_str() != "-" => validate_file_inputs(p, stderr_path, exit_code),
        _ => {
            let stdout_text = read_input(None).map_err(InputError::Stdout)?;
            let stderr_text = match stderr_path {
                Some(path) => Some(std::fs::read_to_string(path).map_err(InputError::Stderr)?),
                None => None,
            };
            Ok(validate_streams(
                &stdout_text,
                stderr_text.as_deref(),
                Some(exit_code),
            ))
        }
    }
}

fn validate_file_inputs(
    stdout_path: &Path,
    stderr_path: Option<&Path>,
    exit_code: i32,
) -> Result<ValidationResult, InputError> {
    let (schema_version, newer) = discover_schema_file(stdout_path).map_err(InputError::Stdout)?;
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut schema_version = schema_version;
    let line_count = validate_stdout_reader(
        open_buf(stdout_path).map_err(InputError::Stdout)?,
        newer,
        Some(exit_code),
        &mut errors,
        &mut warnings,
        &mut schema_version,
    )
    .map_err(InputError::Stdout)?;
    push_newer_warning(newer, schema_version.as_deref(), &mut warnings);

    if let Some(path) = stderr_path {
        validate_stderr_reader(
            open_buf(path).map_err(InputError::Stderr)?,
            newer,
            &mut errors,
            &mut warnings,
        )
        .map_err(InputError::Stderr)?;
    }

    Ok(finish_result(schema_version, line_count, errors, warnings))
}

fn push_newer_warning(newer: bool, schema_version: Option<&str>, warnings: &mut Vec<Issue>) {
    if newer {
        warnings.push(Issue::new(
            None,
            "stdout",
            "newer_schema",
            Some("/version"),
            format!(
                "出力のスキーマバージョン {} は検証ツールの {} より新しいです",
                schema_version.unwrap_or("?"),
                SCHEMA_VERSION
            ),
            "検証ツールを更新するか、対応している version で出力してください",
            None,
        ));
    }
}

fn finish_result(
    schema_version: Option<String>,
    line_count: usize,
    errors: Vec<Issue>,
    warnings: Vec<Issue>,
) -> ValidationResult {
    let valid = errors.is_empty();
    ValidationResult {
        type_: "validation_result".into(),
        version: RESULT_VERSION.into(),
        valid,
        schema_version,
        lines: line_count,
        errors,
        warnings,
    }
}

fn open_buf(path: &Path) -> io::Result<BufReader<File>> {
    Ok(BufReader::with_capacity(READ_BUF, File::open(path)?))
}

fn discover_schema_text(text: &str) -> (Option<String>, bool) {
    for line in Lines::new(text) {
        if let Some(found) = schema_from_line(line) {
            return found;
        }
    }
    (None, false)
}

fn discover_schema_file(path: &Path) -> io::Result<(Option<String>, bool)> {
    let mut reader = open_buf(path)?;
    let mut buf = String::new();
    loop {
        buf.clear();
        let n = reader.read_line(&mut buf)?;
        if n == 0 {
            break;
        }
        normalize_read_line(&mut buf);
        if let Some(found) = schema_from_line(&buf) {
            return Ok(found);
        }
    }
    Ok((None, false))
}

fn schema_from_line(line: &str) -> Option<(Option<String>, bool)> {
    if let LineKind::JsonObject(v) = classify_line(line) {
        if object_type(&v) == Some("schema") {
            if let Some(ver) = v.get("version").and_then(Value::as_str) {
                return Some((Some(ver.to_string()), is_newer_than_tool(ver)));
            }
        }
    }
    None
}

fn validate_stdout_iter<'a, I>(
    lines: I,
    mut newer: bool,
    exit_code: Option<i32>,
    errors: &mut Vec<Issue>,
    warnings: &mut Vec<Issue>,
    schema_version: &mut Option<String>,
) -> usize
where
    I: IntoIterator<Item = &'a str>,
{
    let mut state = StdoutState::new();
    for (idx, raw) in lines.into_iter().enumerate() {
        state.push_line(idx + 1, raw, &mut newer, errors, warnings, schema_version);
    }
    state.finish(exit_code, errors);
    state.line_count
}

fn validate_stdout_reader<R: BufRead>(
    mut reader: R,
    mut newer: bool,
    exit_code: Option<i32>,
    errors: &mut Vec<Issue>,
    warnings: &mut Vec<Issue>,
    schema_version: &mut Option<String>,
) -> io::Result<usize> {
    let mut state = StdoutState::new();
    let mut buf = String::new();
    let mut line_no = 0usize;
    loop {
        buf.clear();
        let n = reader.read_line(&mut buf)?;
        if n == 0 {
            break;
        }
        normalize_read_line(&mut buf);
        line_no += 1;
        state.push_line(line_no, &buf, &mut newer, errors, warnings, schema_version);
    }
    state.finish(exit_code, errors);
    Ok(state.line_count)
}

struct StdoutState {
    seen_schema: bool,
    schema_count: usize,
    summary_count: usize,
    seen_summary: bool,
    first_nonempty: Option<usize>,
    last_event_is_summary: bool,
    started: HashMap<String, usize>,
    finished: HashSet<String>,
    last_summary_status: Option<String>,
    last_summary_line: Option<usize>,
    last_summary_raw: Option<String>,
    first_raw: Option<String>,
    line_count: usize,
}

impl StdoutState {
    fn new() -> Self {
        Self {
            seen_schema: false,
            schema_count: 0,
            summary_count: 0,
            seen_summary: false,
            first_nonempty: None,
            last_event_is_summary: false,
            started: HashMap::new(),
            finished: HashSet::new(),
            last_summary_status: None,
            last_summary_line: None,
            last_summary_raw: None,
            first_raw: None,
            line_count: 0,
        }
    }

    fn push_line(
        &mut self,
        line_no: usize,
        raw: &str,
        newer: &mut bool,
        errors: &mut Vec<Issue>,
        warnings: &mut Vec<Issue>,
        schema_version: &mut Option<String>,
    ) {
        self.line_count = line_no;
        if self.first_raw.is_none() {
            self.first_raw = Some(raw.to_string());
        }
        match classify_line(raw) {
            LineKind::Empty => {
                self.note_non_schema_first(line_no, raw, errors);
                errors.push(Issue::new(
                    Some(line_no),
                    "stdout",
                    "plain_text",
                    None,
                    "JSON ではない行があります",
                    "そのまま見せたいテキストは {\"type\":\"text\",\"text\":\"...\"} として出してください",
                    Some(raw),
                ));
                self.last_event_is_summary = false;
            }
            LineKind::PlainText => {
                self.note_non_schema_first(line_no, raw, errors);
                errors.push(Issue::new(
                    Some(line_no),
                    "stdout",
                    "plain_text",
                    None,
                    "JSON ではない行があります",
                    "そのまま見せたいテキストは {\"type\":\"text\",\"text\":\"...\"} として出してください",
                    Some(raw),
                ));
                self.last_event_is_summary = false;
            }
            LineKind::InvalidJson => {
                self.note_non_schema_first(line_no, raw, errors);
                errors.push(Issue::new(
                    Some(line_no),
                    "stdout",
                    "invalid_json",
                    None,
                    "JSON として読めない行があります",
                    "1行に1つの正しい JSON オブジェクトを出してください。文字列の \" と \\ はエスケープしてください",
                    Some(raw),
                ));
                self.last_event_is_summary = false;
            }
            LineKind::JsonOther => {
                self.note_non_schema_first(line_no, raw, errors);
                errors.push(Issue::new(
                    Some(line_no),
                    "stdout",
                    "not_object",
                    None,
                    "JSON だがオブジェクトではありません",
                    "1行に1つの JSON オブジェクトを出してください",
                    Some(raw),
                ));
                self.last_event_is_summary = false;
            }
            LineKind::JsonObject(value) => {
                if self.first_nonempty.is_none() {
                    self.first_nonempty = Some(line_no);
                }
                let ty = object_type(&value).map(str::to_string);
                if ty.as_deref() == Some("schema") {
                    self.schema_count += 1;
                    if let Some(ver) = value.get("version").and_then(Value::as_str) {
                        if schema_version.is_none() {
                            *schema_version = Some(ver.to_string());
                            *newer = is_newer_than_tool(ver);
                        }
                    }
                    if self.schema_count > 1 {
                        errors.push(Issue::new(
                            Some(line_no),
                            "stdout",
                            "duplicate_schema",
                            None,
                            "schema イベントが複数あります",
                            "schema イベントは先頭に1回だけ出してください",
                            Some(raw),
                        ));
                    }
                    self.seen_schema = true;
                } else if !self.seen_schema && self.first_nonempty == Some(line_no) {
                    errors.push(Issue::new(
                        Some(line_no),
                        "stdout",
                        "missing_schema",
                        None,
                        "先頭に schema イベントがありません",
                        "最初の行に {\"type\":\"schema\",\"version\":\"0.1\"} を出してください",
                        Some(raw),
                    ));
                }

                if self.seen_summary {
                    errors.push(Issue::new(
                        Some(line_no),
                        "stdout",
                        "after_summary",
                        None,
                        "summary のあとにイベントがあります",
                        "summary は最後に1つだけ出してください",
                        Some(raw),
                    ));
                }

                let event_issues = validate_event(&value, Some(line_no), "stdout", raw, *newer);
                for issue in event_issues {
                    if Issue::is_warning_code(&issue.code) {
                        warnings.push(issue);
                    } else {
                        errors.push(issue);
                    }
                }

                if ty.as_deref() == Some("summary") {
                    self.summary_count += 1;
                    if self.summary_count > 1 {
                        errors.push(Issue::new(
                            Some(line_no),
                            "stdout",
                            "duplicate_summary",
                            None,
                            "summary イベントが複数あります",
                            "summary は最後に1つだけ出してください",
                            Some(raw),
                        ));
                    }
                    self.seen_summary = true;
                    self.last_event_is_summary = true;
                    self.last_summary_status = value
                        .get("status")
                        .and_then(Value::as_str)
                        .map(str::to_string);
                    self.last_summary_line = Some(line_no);
                    self.last_summary_raw = Some(raw.to_string());
                } else {
                    self.last_event_is_summary = false;
                }

                if ty.as_deref() == Some("step") {
                    check_step_flow(
                        &value,
                        line_no,
                        raw,
                        &mut self.started,
                        &mut self.finished,
                        errors,
                    );
                }

                if ty.as_deref() == Some("table") {
                    check_table_width(&value, line_no, raw, errors);
                }
            }
        }
    }

    fn note_non_schema_first(&mut self, line_no: usize, raw: &str, errors: &mut Vec<Issue>) {
        if self.first_nonempty.is_none() {
            self.first_nonempty = Some(line_no);
            errors.push(Issue::new(
                Some(line_no),
                "stdout",
                "missing_schema",
                None,
                "先頭に schema イベントがありません",
                "最初の行に {\"type\":\"schema\",\"version\":\"0.1\"} を出してください",
                Some(raw),
            ));
        }
    }

    fn finish(&self, exit_code: Option<i32>, errors: &mut Vec<Issue>) {
        if self.line_count == 0 || self.first_nonempty.is_none() {
            errors.push(Issue::new(
                Some(1),
                "stdout",
                "missing_schema",
                None,
                "先頭に schema イベントがありません",
                "最初の行に {\"type\":\"schema\",\"version\":\"0.1\"} を出してください",
                None,
            ));
        } else if !self.seen_schema && !errors.iter().any(|e| e.code == "missing_schema") {
            errors.push(Issue::new(
                Some(1),
                "stdout",
                "missing_schema",
                None,
                "先頭に schema イベントがありません",
                "最初の行に {\"type\":\"schema\",\"version\":\"0.1\"} を出してください",
                self.first_raw.as_deref(),
            ));
        }

        if self.summary_count == 0 {
            errors.push(Issue::new(
                None,
                "stdout",
                "missing_summary",
                None,
                "summary イベントがありません",
                "最後に {\"type\":\"summary\",\"status\":\"success\"} または失敗の内容を出してください",
                None,
            ));
        } else if !self.last_event_is_summary && self.summary_count > 0 {
            errors.push(Issue::new(
                None,
                "stdout",
                "missing_summary",
                None,
                "最後のイベントが summary ではありません",
                "最後に summary を1つ出してください",
                None,
            ));
        }

        let abnormal = matches!(exit_code, Some(code) if code != 0);
        if !abnormal {
            for (id, start_line) in &self.started {
                if !self.finished.contains(id) {
                    errors.push(Issue::new(
                        Some(*start_line),
                        "stdout",
                        "step_without_done",
                        Some("/id"),
                        format!("step \"{id}\" の start に対応する done がありません"),
                        format!("同じ id \"{id}\" で {{\"type\":\"step\",\"id\":\"{id}\",\"state\":\"done\",\"status\":\"success\"}} などを出してください"),
                        None,
                    ));
                }
            }
        }

        if let (Some(code), Some(status)) = (exit_code, self.last_summary_status.as_deref()) {
            let expect_success = code == 0;
            let is_success = status == "success";
            if expect_success != is_success {
                errors.push(Issue::new(
                    self.last_summary_line,
                    "stdout",
                    "exit_status_mismatch",
                    Some("/status"),
                    format!("終了コード {code} と summary.status \"{status}\" が食い違っています"),
                    "終了コードが 0 なら summary.status を success、0 以外なら failed にしてください",
                    self.last_summary_raw.as_deref(),
                ));
            }
        }
    }
}

fn validate_stderr_iter<'a, I>(
    lines: I,
    newer: bool,
    errors: &mut Vec<Issue>,
    warnings: &mut Vec<Issue>,
) where
    I: IntoIterator<Item = &'a str>,
{
    for (idx, raw) in lines.into_iter().enumerate() {
        validate_stderr_line(idx + 1, raw, newer, errors, warnings);
    }
}

fn validate_stderr_reader<R: BufRead>(
    mut reader: R,
    newer: bool,
    errors: &mut Vec<Issue>,
    warnings: &mut Vec<Issue>,
) -> io::Result<()> {
    let mut buf = String::new();
    let mut line_no = 0usize;
    loop {
        buf.clear();
        let n = reader.read_line(&mut buf)?;
        if n == 0 {
            break;
        }
        normalize_read_line(&mut buf);
        line_no += 1;
        validate_stderr_line(line_no, &buf, newer, errors, warnings);
    }
    Ok(())
}

fn validate_stderr_line(
    line_no: usize,
    raw: &str,
    newer: bool,
    errors: &mut Vec<Issue>,
    warnings: &mut Vec<Issue>,
) {
    match classify_line(raw) {
        LineKind::Empty | LineKind::PlainText => {
            warnings.push(Issue::new(
                Some(line_no),
                "stderr",
                "stderr_plain_text",
                None,
                "stderr に JSON ではない行があります",
                "できれば stderr も JSON の行にするか、text イベント (source: stderr) として stdout に出してください",
                Some(raw),
            ));
        }
        LineKind::InvalidJson => {
            warnings.push(Issue::new(
                Some(line_no),
                "stderr",
                "stderr_plain_text",
                None,
                "stderr に JSON として読めない行があります",
                "stderr の診断も JSON にするか、制御できない出力は警告として扱われます",
                Some(raw),
            ));
        }
        LineKind::JsonOther => {
            warnings.push(Issue::new(
                Some(line_no),
                "stderr",
                "stderr_plain_text",
                None,
                "stderr の JSON がオブジェクトではありません",
                "stderr にイベントを出す場合は JSON オブジェクトにしてください",
                Some(raw),
            ));
        }
        LineKind::JsonObject(value) => {
            let event_issues = validate_event(&value, Some(line_no), "stderr", raw, newer);
            for issue in event_issues {
                if Issue::is_warning_code(&issue.code) {
                    warnings.push(issue);
                } else {
                    errors.push(issue);
                }
            }
        }
    }
}

fn check_step_flow(
    value: &Value,
    line_no: usize,
    raw: &str,
    started: &mut HashMap<String, usize>,
    finished: &mut HashSet<String>,
    errors: &mut Vec<Issue>,
) {
    let Some(id) = value.get("id").and_then(Value::as_str) else {
        return;
    };
    let Some(state) = value.get("state").and_then(Value::as_str) else {
        return;
    };
    match state {
        "start" => {
            started.insert(id.to_string(), line_no);
            finished.remove(id);
        }
        "progress" | "done" => {
            if !started.contains_key(id) {
                errors.push(Issue::new(
                    Some(line_no),
                    "stdout",
                    "step_without_start",
                    Some("/id"),
                    format!("step \"{id}\" の {state} より前に start がありません"),
                    format!("先に {{\"type\":\"step\",\"id\":\"{id}\",\"state\":\"start\"}} を出してください"),
                    Some(raw),
                ));
            }
            if state == "done" {
                finished.insert(id.to_string());
            }
        }
        _ => {}
    }
}

fn check_table_width(value: &Value, line_no: usize, raw: &str, errors: &mut Vec<Issue>) {
    let Some(cols) = value.get("columns").and_then(Value::as_array) else {
        return;
    };
    let Some(rows) = value.get("rows").and_then(Value::as_array) else {
        return;
    };
    let width = cols.len();
    for (i, row) in rows.iter().enumerate() {
        if let Some(cells) = row.as_array() {
            if cells.len() != width {
                errors.push(Issue::new(
                    Some(line_no),
                    "stdout",
                    "table_row_width",
                    Some(&format!("/rows/{i}")),
                    format!(
                        "表の行の要素数 {} が列数 {width} と一致しません",
                        cells.len()
                    ),
                    "各行の要素数を columns の数と揃えてください",
                    Some(raw),
                ));
            }
        }
    }
}

pub fn format_text(result: &ValidationResult) -> String {
    let mut out = String::new();
    if result.valid && result.warnings.is_empty() {
        out.push_str("tympan: 検証に成功しました。形式の問題はありません\n");
        return out;
    }
    if result.valid {
        out.push_str("tympan: 違反はありません（警告のみ）\n");
    } else {
        out.push_str("tympan: 検証に失敗しました\n");
    }
    for issue in &result.errors {
        format_issue(&mut out, "違反", issue);
    }
    for issue in &result.warnings {
        format_issue(&mut out, "警告", issue);
    }
    out
}

fn format_issue(out: &mut String, kind: &str, issue: &Issue) {
    match issue.line {
        Some(n) => out.push_str(&format!(
            "tympan: {kind} {} {n}行目: {}\n",
            issue.stream, issue.message
        )),
        None => out.push_str(&format!("tympan: {kind}: {}\n", issue.message)),
    }
    if let Some(raw) = &issue.raw {
        if !raw.is_empty() {
            out.push_str(&format!("    {raw}\n"));
        }
    }
    out.push_str(&format!("    修正: {}\n", issue.fix));
}
