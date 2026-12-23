use std::io::{self, BufRead, Write};

use serde_json::json;

/// Wrap each stdin line as a `text` event, with JSON escaping.
pub fn wrap_text_lines(source: Option<&str>) -> i32 {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut reader = stdin.lock();
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                if line.ends_with('\n') {
                    line.pop();
                    if line.ends_with('\r') {
                        line.pop();
                    }
                }
                let mut event = json!({
                    "type": "text",
                    "text": line,
                });
                if let Some(src) = source {
                    event["source"] = json!(src);
                }
                if writeln!(stdout, "{event}").is_err() {
                    return 2;
                }
                let _ = stdout.flush();
            }
            Err(err) => {
                eprintln!("tympan: 入力を読めません: {err}");
                return 2;
            }
        }
    }
    0
}
