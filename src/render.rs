use std::collections::HashMap;
use std::io::{self, Write};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::classify::{classify_line, object_type, LineKind};
use crate::event::{Event, StatusLevel, StepState, StepStatus};
use crate::issue::Issue;
use crate::schema::{is_newer_than_tool, is_renderable_with_issues, validate_event};
use crate::theme::{Theme, BLUE, BOLD, CYAN, DIM, GREEN, RED, RESET, YELLOW};
use crate::width::{
    display_width, pad_to_width, strip_ansi, truncate_to_width, visible_is_empty, wrap_to_width,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Rich,
    Plain,
    Ascii,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorWhen {
    Auto,
    Always,
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningsFormat {
    Text,
    Json,
}

pub type RenderOptions = crate::display::DisplayProfile;

struct LiveStep {
    id: String,
    message: String,
    started: Instant,
    current: Option<f64>,
    total: Option<f64>,
}

pub struct Renderer<W: Write, E: Write> {
    out: W,
    err: E,
    opts: RenderOptions,
    theme: Theme,
    live: Vec<LiveStep>,
    live_drawn: usize,
    tick: usize,
    warning_counts: HashMap<String, usize>,
    warning_total: usize,
    seen_schema: bool,
    newer_schema: bool,
    stdout_line: usize,
    stderr_line: usize,
    started_ids: HashMap<String, usize>,
    finished_ids: HashMap<String, ()>,
    summary_count: usize,
    schema_count: usize,
    last_progress_emit: HashMap<String, Instant>,
    wrote_any: bool,
    last_blank: bool,
}

impl<W: Write, E: Write> Renderer<W, E> {
    pub fn new(out: W, err: E, opts: RenderOptions) -> Self {
        let unicode = opts.unicode;
        Self {
            out,
            err,
            opts,
            theme: Theme { unicode },
            live: Vec::new(),
            live_drawn: 0,
            tick: 0,
            warning_counts: HashMap::new(),
            warning_total: 0,
            seen_schema: false,
            newer_schema: false,
            stdout_line: 0,
            stderr_line: 0,
            started_ids: HashMap::new(),
            finished_ids: HashMap::new(),
            summary_count: 0,
            schema_count: 0,
            last_progress_emit: HashMap::new(),
            wrote_any: false,
            last_blank: false,
        }
    }

    pub fn handle_line(&mut self, stream: &str, line: &str) -> io::Result<()> {
        let line_no = if stream == "stderr" {
            self.stderr_line += 1;
            self.stderr_line
        } else {
            self.stdout_line += 1;
            self.stdout_line
        };

        let kind = classify_line(line);
        if stream == "stdout" && line_no == 1 {
            let is_schema = matches!(
                &kind,
                LineKind::JsonObject(v) if object_type(v) == Some("schema")
            );
            if !is_schema {
                self.warn_issue(Issue::new(
                    Some(1),
                    "stdout",
                    "missing_schema",
                    None,
                    "先頭に schema イベントがありません",
                    "最初の行に {\"type\":\"schema\",\"version\":\"0.1\"} を出してください",
                    Some(line),
                ))?;
            }
        }

        match kind {
            LineKind::Empty => {
                if stream == "stdout" {
                    self.warn_issue(Issue::new(
                        Some(line_no),
                        stream,
                        "plain_text",
                        None,
                        "JSON ではない行があります",
                        "そのまま見せたいテキストは {\"type\":\"text\",\"text\":\"...\"} として出してください",
                        Some(line),
                    ))?;
                } else {
                    self.warn_issue(Issue::new(
                        Some(line_no),
                        stream,
                        "stderr_plain_text",
                        None,
                        "stderr に JSON ではない行があります",
                        "できれば stderr も JSON の行にするか、text イベントとして出してください",
                        Some(line),
                    ))?;
                }
                self.commit_raw("")?;
            }
            LineKind::PlainText => {
                if stream == "stdout" {
                    self.warn_issue(Issue::new(
                        Some(line_no),
                        stream,
                        "plain_text",
                        None,
                        "JSON ではない行があります",
                        "そのまま見せたいテキストは {\"type\":\"text\",\"text\":\"...\"} として出してください",
                        Some(line),
                    ))?;
                } else {
                    self.warn_issue(Issue::new(
                        Some(line_no),
                        stream,
                        "stderr_plain_text",
                        None,
                        "stderr に JSON ではない行があります",
                        "できれば stderr も JSON の行にするか、text イベントとして出してください",
                        Some(line),
                    ))?;
                }
                self.commit_raw(line)?;
            }
            LineKind::InvalidJson => {
                self.warn_issue(Issue::new(
                    Some(line_no),
                    stream,
                    "invalid_json",
                    None,
                    "JSON として読めない行があります",
                    "1行に1つの正しい JSON オブジェクトを出してください。文字列の \" と \\ はエスケープしてください",
                    Some(line),
                ))?;
                self.commit_raw(line)?;
            }
            LineKind::JsonOther => {
                self.warn_issue(Issue::new(
                    Some(line_no),
                    stream,
                    "not_object",
                    None,
                    "JSON だがオブジェクトではありません",
                    "1行に1つの JSON オブジェクトを出してください",
                    Some(line),
                ))?;
                self.commit_raw(line)?;
            }
            LineKind::JsonObject(value) => {
                if object_type(&value) == Some("schema") {
                    self.schema_count += 1;
                    self.seen_schema = true;
                    if let Some(ver) = value.get("version").and_then(Value::as_str) {
                        self.newer_schema = is_newer_than_tool(ver);
                    }
                    if self.schema_count > 1 {
                        self.warn_issue(Issue::new(
                            Some(line_no),
                            stream,
                            "duplicate_schema",
                            None,
                            "schema イベントが複数あります",
                            "schema イベントは先頭に1回だけ出してください",
                            Some(line),
                        ))?;
                    }
                }
                if self.summary_count > 0 {
                    self.warn_issue(Issue::new(
                        Some(line_no),
                        stream,
                        "after_summary",
                        None,
                        "summary のあとにイベントがあります",
                        "summary は最後に1つだけ出してください",
                        Some(line),
                    ))?;
                }

                let issues = validate_event(&value, Some(line_no), stream, line, self.newer_schema);
                let renderable = is_renderable_with_issues(&value, &issues);
                for issue in issues {
                    self.warn_issue(issue)?;
                }

                if object_type(&value) == Some("summary") {
                    self.summary_count += 1;
                    if self.summary_count > 1 {
                        self.warn_issue(Issue::new(
                            Some(line_no),
                            stream,
                            "duplicate_summary",
                            None,
                            "summary イベントが複数あります",
                            "summary は最後に1つだけ出してください",
                            Some(line),
                        ))?;
                    }
                }

                if renderable {
                    if let Some(event) = Event::from_renderable(&value) {
                        self.render_event(&event)?;
                    } else {
                        self.commit_raw(line)?;
                    }
                } else {
                    self.commit_raw(line)?;
                }
            }
        }
        Ok(())
    }

    pub fn tick_spinner(&mut self) -> io::Result<()> {
        if self.opts.live && !self.live.is_empty() {
            self.tick = self.tick.wrapping_add(1);
            self.redraw_live()?;
        }
        Ok(())
    }

    pub fn finish(&mut self) -> io::Result<()> {
        if !self.seen_schema && self.stdout_line == 0 {
            self.warn_issue(Issue::new(
                Some(1),
                "stdout",
                "missing_schema",
                None,
                "先頭に schema イベントがありません",
                "最初の行に {\"type\":\"schema\",\"version\":\"0.1\"} を出してください",
                None,
            ))?;
        }
        if self.summary_count == 0 {
            self.warn_issue(Issue::new(
                None,
                "stdout",
                "missing_summary",
                None,
                "summary イベントがありません",
                "最後に {\"type\":\"summary\",\"status\":\"success\"} または失敗の内容を出してください",
                None,
            ))?;
        }

        let unfinished = std::mem::take(&mut self.live);
        self.clear_live()?;
        for step in unfinished {
            let elapsed = format_duration(step.started.elapsed());
            let msg = if step.message.is_empty() {
                step.id.clone()
            } else {
                step.message.clone()
            };
            let line = format!(
                "{} {msg} (完了が報告されませんでした, {elapsed})",
                self.theme.incomplete()
            );
            self.commit_styled(&line, None)?;
            self.warn_issue(Issue::new(
                None,
                "stdout",
                "step_without_done",
                Some("/id"),
                format!("step \"{}\" の start に対応する done がありません", step.id),
                format!("同じ id \"{}\" で done を出してください", step.id),
                None,
            ))?;
        }

        if self.warning_total > 0 {
            writeln!(
                self.err,
                "tympan: 出力に {} 件の形式の問題があります。詳しくは tympan validate で確認できます",
                self.warning_total
            )?;
            self.err.flush()?;
        }
        self.out.flush()?;
        Ok(())
    }

    fn render_event(&mut self, event: &Event<'_>) -> io::Result<()> {
        match event {
            Event::Schema => Ok(()),
            Event::Status { level, message } => self.render_status(*level, message),
            Event::Section { title } => self.render_section(title),
            Event::Step {
                id,
                state,
                message,
                current,
                total,
                status,
                duration_ms,
            } => self.render_step(id, *state, message, *current, *total, *status, *duration_ms),
            Event::List { ordered, items } => self.render_list(*ordered, items),
            Event::Table { columns, rows } => self.render_table(columns, rows),
            Event::Kv { items } => self.render_kv(items),
            Event::Text { text } => self.commit_raw(text),
            Event::Error {
                message,
                location,
                cause,
                next_action,
            } => self.render_error(
                message,
                location.as_deref(),
                cause.as_deref(),
                next_action.as_deref(),
            ),
            Event::Summary {
                failed,
                message,
                cause,
                next_action,
                counts,
            } => self.render_summary(
                *failed,
                message.as_deref(),
                cause.as_deref(),
                next_action.as_deref(),
                counts,
            ),
        }
    }

    fn render_status(&mut self, level: StatusLevel, message: &str) -> io::Result<()> {
        if level == StatusLevel::Debug && !self.opts.verbose {
            return Ok(());
        }
        let (sym, color) = match level {
            StatusLevel::Success => (self.theme.success(), Some(GREEN)),
            StatusLevel::Warn => (self.theme.warn(), Some(YELLOW)),
            StatusLevel::Error => (self.theme.error(), Some(RED)),
            StatusLevel::Debug => (self.theme.debug(), Some(DIM)),
            StatusLevel::Info => (self.theme.info(), Some(BLUE)),
        };
        self.write_prefixed(sym, message, color, level == StatusLevel::Debug)
    }

    fn render_section(&mut self, title: &str) -> io::Result<()> {
        self.ensure_blank_line()?;
        let arrow = if self.opts.color {
            format!("{CYAN}==>{RESET}")
        } else {
            "==>".to_string()
        };
        let title_styled = self.decorate(title, Some(BOLD), false);
        self.commit_styled(&format!("{arrow} {title_styled}"), None)
    }

    #[allow(clippy::too_many_arguments)]
    fn render_step(
        &mut self,
        id: &str,
        state: StepState,
        message: &str,
        current: Option<f64>,
        total: Option<f64>,
        status: StepStatus,
        duration_ms: Option<u64>,
    ) -> io::Result<()> {
        match state {
            StepState::Start => {
                self.started_ids.insert(id.to_string(), self.stdout_line);
                let msg = if message.is_empty() {
                    id.to_string()
                } else {
                    message.to_string()
                };
                if self.opts.live {
                    self.live.push(LiveStep {
                        id: id.to_string(),
                        message: msg,
                        started: Instant::now(),
                        current: None,
                        total: None,
                    });
                    self.redraw_live()?;
                } else {
                    self.commit_styled(&format!("{} {msg}", self.theme.plain_start()), None)?;
                    self.live.push(LiveStep {
                        id: id.to_string(),
                        message: msg,
                        started: Instant::now(),
                        current: None,
                        total: None,
                    });
                }
            }
            StepState::Progress => {
                if let Some(step) = self.live.iter_mut().find(|s| s.id == id) {
                    if !message.is_empty() {
                        step.message = message.to_string();
                    }
                    step.current = current.or(step.current);
                    step.total = total.or(step.total);
                }
                if self.opts.live {
                    self.redraw_live()?;
                } else if self.opts.progress_lines {
                    let now = Instant::now();
                    let emit = self
                        .last_progress_emit
                        .get(id)
                        .map(|t| now.duration_since(*t) >= Duration::from_millis(200))
                        .unwrap_or(true);
                    if emit {
                        self.last_progress_emit.insert(id.to_string(), now);
                        let step_msg = self
                            .live
                            .iter()
                            .find(|s| s.id == id)
                            .map(|s| s.message.clone())
                            .unwrap_or_else(|| message.to_string());
                        let mut line = format!("{} {step_msg}", self.theme.plain_start());
                        if let (Some(c), Some(t)) = (current, total) {
                            line.push_str(&format!(" {}/{}", trim_num(c), trim_num(t)));
                        } else if let Some(c) = current {
                            line.push_str(&format!(" {}", trim_num(c)));
                        }
                        self.commit_styled(&line, None)?;
                    }
                }
            }
            StepState::Done => {
                self.finished_ids.insert(id.to_string(), ());
                let started = self.live.iter().find(|s| s.id == id).map(|s| s.started);
                self.live.retain(|s| s.id != id);
                if self.opts.live {
                    self.clear_live()?;
                }
                let duration = duration_ms
                    .map(|ms| format_duration(Duration::from_millis(ms)))
                    .or_else(|| started.map(|t| format_duration(t.elapsed())));
                let msg = if message.is_empty() {
                    id.to_string()
                } else {
                    message.to_string()
                };
                let (sym, color) = match status {
                    StepStatus::Failed => (self.theme.error(), Some(RED)),
                    StepStatus::Skipped => (self.theme.skipped(), Some(DIM)),
                    StepStatus::Success => (self.theme.success(), Some(GREEN)),
                };
                let mut text = msg;
                if status != StepStatus::Skipped {
                    if let Some(d) = duration {
                        text.push_str(&format!(" ({d})"));
                    }
                }
                self.write_prefixed(sym, &text, color, status == StepStatus::Skipped)?;
                if self.opts.live {
                    self.redraw_live()?;
                }
            }
        }
        Ok(())
    }

    fn render_list(&mut self, ordered: bool, items: &[&str]) -> io::Result<()> {
        for (i, text) in items.iter().enumerate() {
            let prefix = if ordered {
                format!("  {}. ", i + 1)
            } else {
                "  - ".to_string()
            };
            self.write_indented(&prefix, text)?;
        }
        Ok(())
    }

    fn render_table(&mut self, columns: &[&str], rows: &[Vec<&str>]) -> io::Result<()> {
        if columns.is_empty() {
            return Ok(());
        }

        self.ensure_blank_line()?;

        let indent = 2usize;
        let gap = 2usize;
        let avail = self.opts.width.saturating_sub(indent);
        let mut widths: Vec<usize> = columns.iter().map(|c| display_width(c)).collect();
        for row in rows {
            for (i, cell) in row.iter().enumerate() {
                if i < widths.len() {
                    widths[i] = widths[i].max(display_width(cell));
                }
            }
        }
        let total = |ws: &[usize]| ws.iter().sum::<usize>() + gap * ws.len().saturating_sub(1);

        if total(&widths) > avail && avail < columns.len() * 6 {
            // Extremely narrow: fall back to kv-like rows.
            for row in rows {
                for (i, col) in columns.iter().enumerate() {
                    let cell = row.get(i).copied().unwrap_or("");
                    self.write_indented(&format!("  {col}: "), cell)?;
                }
            }
            self.ensure_blank_line()?;
            return Ok(());
        }

        while total(&widths) > avail {
            if let Some((idx, _)) = widths.iter().enumerate().max_by_key(|(_, w)| *w) {
                if widths[idx] <= 1 {
                    break;
                }
                widths[idx] -= 1;
            } else {
                break;
            }
        }

        let ellipsis = self.theme.ellipsis();
        let format_row = |cells: &[&str]| -> String {
            let mut parts = Vec::new();
            for (i, width) in widths.iter().enumerate() {
                let raw = cells.get(i).copied().unwrap_or("");
                let clipped = if display_width(raw) > *width {
                    truncate_to_width(raw, *width, ellipsis)
                } else {
                    raw.to_string()
                };
                if i + 1 == widths.len() {
                    parts.push(clipped);
                } else {
                    parts.push(pad_to_width(&clipped, *width));
                }
            }
            format!("  {}", parts.join("  "))
        };

        let header = format_row(columns);
        let header_styled = self.decorate(&header, Some(BOLD), false);
        self.commit_styled(&header_styled, None)?;
        let rule = self.header_rule(&widths);
        let rule_styled = self.decorate(&rule, Some(DIM), true);
        self.commit_styled(&rule_styled, None)?;
        for row in rows {
            let line = format_row(row);
            self.commit_styled(&line, None)?;
        }
        self.ensure_blank_line()?;
        Ok(())
    }

    fn header_rule(&self, widths: &[usize]) -> String {
        let unit = self.theme.header_rule();
        let parts: Vec<String> = widths
            .iter()
            .map(|width| {
                let mut piece = String::new();
                while display_width(&piece) + display_width(unit) <= *width {
                    piece.push_str(unit);
                }
                piece
            })
            .collect();
        format!("  {}", parts.join("  "))
    }

    fn render_kv(&mut self, items: &[(&str, &str)]) -> io::Result<()> {
        if items.is_empty() {
            return Ok(());
        }
        self.ensure_blank_line()?;
        let mut key_width = 0usize;
        for (key, _) in items {
            key_width = key_width.max(display_width(key));
        }
        for (key, val) in items {
            let padded = pad_to_width(key, key_width);
            let key_styled = self.decorate(&padded, Some(DIM), true);
            let line = format!("  {key_styled}  {val}");
            // wrap value if needed
            let prefix_width = 2 + key_width + 2;
            if display_width(&strip_ansi(&line)) <= self.opts.width {
                self.commit_styled(&line, None)?;
            } else {
                let avail = self.opts.width.saturating_sub(prefix_width).max(1);
                let wrapped = wrap_to_width(val, avail);
                for (i, chunk) in wrapped.iter().enumerate() {
                    if i == 0 {
                        self.commit_styled(&format!("  {key_styled}  {chunk}"), None)?;
                    } else {
                        self.commit_styled(&format!("{}{chunk}", " ".repeat(prefix_width)), None)?;
                    }
                }
            }
        }
        self.ensure_blank_line()?;
        Ok(())
    }

    fn render_error(
        &mut self,
        message: &str,
        location: Option<&str>,
        cause: Option<&str>,
        next_action: Option<&str>,
    ) -> io::Result<()> {
        let label = if self.opts.color && self.opts.decorations {
            format!("{RED}{BOLD}エラー:{RESET}")
        } else if self.opts.decorations {
            format!("{BOLD}エラー:{RESET}")
        } else {
            "エラー:".to_string()
        };
        let prefix_w = display_width("エラー: ");
        let avail = self.opts.width.saturating_sub(prefix_w).max(1);
        let chunks = wrap_to_width(message, avail);
        for (i, chunk) in chunks.iter().enumerate() {
            if i == 0 {
                self.commit_styled(&format!("{label} {chunk}"), None)?;
            } else {
                self.commit_styled(&format!("{}{chunk}", " ".repeat(prefix_w)), None)?;
            }
        }
        if let Some(loc) = location {
            self.write_indented("    場所: ", loc)?;
        }
        if let Some(cause) = cause {
            self.write_indented("    原因: ", cause)?;
        }
        if let Some(next) = next_action {
            self.write_indented("    次の行動: ", next)?;
        }
        Ok(())
    }

    fn render_summary(
        &mut self,
        failed: bool,
        message: Option<&str>,
        cause: Option<&str>,
        next_action: Option<&str>,
        counts: &[(&'static str, u64)],
    ) -> io::Result<()> {
        self.ensure_blank_line()?;
        let rule = self.theme.header_rule().repeat(20);
        let rule_styled = if self.opts.live {
            self.decorate(&rule, Some(DIM), true)
        } else {
            rule
        };
        self.commit_styled(&rule_styled, None)?;
        let message = message.unwrap_or(if failed {
            "失敗しました"
        } else {
            "完了しました"
        });
        let (sym, color) = if failed {
            (self.theme.error(), Some(RED))
        } else {
            (self.theme.success(), Some(GREEN))
        };
        self.write_prefixed(sym, message, color, false)?;
        if let Some(cause) = cause {
            self.write_indented("    原因: ", cause)?;
        }
        if let Some(next) = next_action {
            self.write_indented("    次の行動: ", next)?;
        }
        if !counts.is_empty() {
            let parts: Vec<String> = counts.iter().map(|(key, n)| format!("{key} {n}")).collect();
            self.write_indented("    件数: ", &parts.join(", "))?;
        }
        Ok(())
    }

    fn write_prefixed(
        &mut self,
        symbol: &str,
        message: &str,
        color: Option<&str>,
        dim_message: bool,
    ) -> io::Result<()> {
        let prefix = format!("{symbol} ");
        let prefix_w = display_width(&prefix);
        let styled_prefix = if self.opts.color {
            if let Some(c) = color {
                format!("{c}{symbol}{RESET} ")
            } else {
                prefix.clone()
            }
        } else if self.opts.decorations && color == Some(DIM) {
            format!("{DIM}{symbol}{RESET} ")
        } else {
            prefix.clone()
        };
        let avail = self.opts.width.saturating_sub(prefix_w).max(1);
        let chunks = wrap_to_width(message, avail);
        for (i, chunk) in chunks.iter().enumerate() {
            let body = if dim_message {
                self.decorate(chunk, Some(DIM), true)
            } else {
                chunk.clone()
            };
            if i == 0 {
                self.commit_styled(&format!("{styled_prefix}{body}"), None)?;
            } else {
                self.commit_styled(&format!("{}{body}", " ".repeat(prefix_w)), None)?;
            }
        }
        Ok(())
    }

    fn write_indented(&mut self, prefix: &str, text: &str) -> io::Result<()> {
        let prefix_w = display_width(prefix);
        let avail = self.opts.width.saturating_sub(prefix_w).max(1);
        let chunks = wrap_to_width(text, avail);
        for (i, chunk) in chunks.iter().enumerate() {
            if i == 0 {
                self.commit_styled(&format!("{prefix}{chunk}"), None)?;
            } else {
                self.commit_styled(&format!("{}{chunk}", " ".repeat(prefix_w)), None)?;
            }
        }
        Ok(())
    }

    fn decorate(&self, text: &str, code: Option<&str>, dim: bool) -> String {
        if !self.opts.decorations {
            return text.to_string();
        }
        if dim && !self.opts.color && !self.opts.decorations {
            return text.to_string();
        }
        if let Some(c) = code {
            if c == DIM || c == BOLD {
                if self.opts.decorations {
                    return format!("{c}{text}{RESET}");
                }
            } else if self.opts.color {
                return format!("{c}{text}{RESET}");
            }
        }
        text.to_string()
    }

    fn commit_raw(&mut self, line: &str) -> io::Result<()> {
        self.commit_styled(line, None)
    }

    fn ensure_blank_line(&mut self) -> io::Result<()> {
        if self.wrote_any && !self.last_blank {
            self.commit_raw("")?;
        }
        Ok(())
    }

    fn commit_styled(&mut self, line: &str, _unused: Option<()>) -> io::Result<()> {
        if self.opts.live && self.live_drawn > 0 {
            self.clear_live()?;
        }
        writeln!(self.out, "{line}")?;
        self.wrote_any = true;
        self.last_blank = visible_is_empty(line);
        if self.opts.flush_each_line {
            self.out.flush()?;
        }
        if self.opts.live && !self.live.is_empty() {
            self.redraw_live()?;
        }
        Ok(())
    }

    fn live_line(&self, step: &LiveStep) -> String {
        let frame = self.theme.spinner_frame(self.tick);
        let elapsed = format_duration(step.started.elapsed());
        let mut body = step.message.clone();
        if let (Some(c), Some(t)) = (step.current, step.total) {
            body.push_str(&format!(" {}/{}", trim_num(c), trim_num(t)));
        } else if let Some(c) = step.current {
            body.push_str(&format!(" {}", trim_num(c)));
        }
        body.push_str(&format!(" {elapsed}"));
        let prefix = format!("{frame} ");
        let max = self.opts.width;
        let mut line = format!("{prefix}{body}");
        if display_width(&line) > max {
            let budget = max.saturating_sub(display_width(&prefix));
            line = format!(
                "{prefix}{}",
                truncate_to_width(&body, budget, self.theme.ellipsis())
            );
        }
        if self.opts.color {
            format!("{CYAN}{frame}{RESET} {body}")
        } else {
            line
        }
    }

    fn redraw_live(&mut self) -> io::Result<()> {
        if !self.opts.live {
            return Ok(());
        }
        self.clear_live()?;
        let lines: Vec<String> = self.live.iter().map(|s| self.live_line(s)).collect();
        for line in &lines {
            writeln!(self.out, "{line}")?;
        }
        self.live_drawn = lines.len();
        self.out.flush()?;
        Ok(())
    }

    fn clear_live(&mut self) -> io::Result<()> {
        if !self.opts.live || self.live_drawn == 0 {
            self.live_drawn = 0;
            return Ok(());
        }
        for _ in 0..self.live_drawn {
            write!(self.out, "\x1b[1A\x1b[2K")?;
        }
        write!(self.out, "\r")?;
        self.live_drawn = 0;
        self.out.flush()?;
        Ok(())
    }

    fn warn_issue(&mut self, issue: Issue) -> io::Result<()> {
        self.warning_total += 1;
        let count = self.warning_counts.entry(issue.code.clone()).or_insert(0);
        *count += 1;
        if *count > 5 {
            return Ok(());
        }
        match self.opts.warnings_format {
            WarningsFormat::Json => {
                let obj = serde_json::json!({
                    "type": "output_warning",
                    "version": "0.1",
                    "line": issue.line,
                    "stream": issue.stream,
                    "code": issue.code,
                    "path": issue.path,
                    "message": issue.message,
                    "fix": issue.fix,
                });
                writeln!(self.err, "{obj}")?;
            }
            WarningsFormat::Text => {
                match issue.line {
                    Some(n) => writeln!(self.err, "tympan: 警告 {n}行目: {}", issue.message)?,
                    None => writeln!(self.err, "tympan: 警告: {}", issue.message)?,
                }
                if let Some(raw) = &issue.raw {
                    if !raw.is_empty() {
                        writeln!(self.err, "    {raw}")?;
                    }
                }
                writeln!(self.err, "    修正: {}", issue.fix)?;
            }
        }
        self.err.flush()?;
        Ok(())
    }
}

fn format_duration(d: Duration) -> String {
    let ms = d.as_millis();
    if ms < 1000 {
        format!("{ms}ms")
    } else {
        format!("{:.1}s", ms as f64 / 1000.0)
    }
}

fn trim_num(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}

pub fn stdout_is_tty() -> bool {
    crate::tty::stdout_is_tty()
}
