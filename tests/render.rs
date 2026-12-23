mod common;

use common::*;
use unicode_width::UnicodeWidthStr;

const SAMPLE: &str = r#"{"type":"schema","version":"0.1"}
{"type":"section","title":"ビルド"}
{"type":"status","level":"info","message":"依存関係を確認しています"}
{"type":"status","level":"success","message":"設定を読み込みました"}
{"type":"status","level":"warn","message":"キャッシュが古いため再取得します"}
{"type":"status","level":"error","message":"接続できませんでした"}
{"type":"status","level":"debug","message":"config path: ./config.json"}
{"type":"step","id":"build","state":"start","message":"コンパイル中"}
{"type":"step","id":"build","state":"done","status":"success","message":"コンパイル完了","duration_ms":4200}
{"type":"list","items":["README.md","src/main.rs"]}
{"type":"table","columns":["ターゲット","結果","時間"],"rows":[["iOS","成功","12.3s"],["macOS","成功","8.1s"]]}
{"type":"kv","items":[{"key":"バージョン","value":"1.4.0"},{"key":"出力先","value":"./dist"}]}
{"type":"text","text":"warning: deprecated option used"}
{"type":"error","message":"アップロードに失敗しました","cause":"認証トークンの期限切れ","next_action":"login コマンドで再ログインする"}
{"type":"summary","status":"failed","message":"2件中1件が失敗しました","cause":"認証トークンの期限切れ","next_action":"login コマンドで再ログインしてから再実行する"}
"#;

fn render(mode: &str, extra: &[&str], env: &[(&str, &str)]) -> String {
    let mut args = vec!["--mode", mode];
    args.extend_from_slice(extra);
    let out = run_tympan_stdin_env(&args, SAMPLE, env);
    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    stdout_str(&out)
}

#[test]
fn plain_mode_hides_debug_and_schema() {
    let stdout = render("plain", &[], &[]);
    assert!(!stdout.contains("schema"), "{stdout}");
    assert!(!stdout.contains("config path"), "{stdout}");
    assert!(stdout.contains("• 依存関係を確認しています"), "{stdout}");
    assert!(stdout.contains("✓ 設定を読み込みました"), "{stdout}");
    assert!(
        stdout.contains("⚠ キャッシュが古いため再取得します"),
        "{stdout}"
    );
    assert!(stdout.contains("✗ 接続できませんでした"), "{stdout}");
    assert!(stdout.contains("> コンパイル中"), "{stdout}");
    assert!(stdout.contains("✓ コンパイル完了 (4.2s)"), "{stdout}");
    assert!(
        stdout.contains("warning: deprecated option used"),
        "{stdout}"
    );
    assert!(stdout.contains("==> ビルド"), "{stdout}");
    assert!(
        stdout.contains("エラー: アップロードに失敗しました"),
        "{stdout}"
    );
    assert!(
        !stdout.contains("✗ エラー:"),
        "error events must not use a leading symbol: {stdout}"
    );
    assert!(
        stdout.contains("    原因: 認証トークンの期限切れ"),
        "{stdout}"
    );
    assert!(stdout.contains("✗ 2件中1件が失敗しました"), "{stdout}");
    assert!(stdout.contains("────────────────────"), "{stdout}");
    assert!(
        !stdout.contains('\u{1b}'),
        "plain must not emit ANSI: {stdout:?}"
    );
    assert!(stdout.contains("──────────  ────  ─────"), "{stdout}");
    assert_table_kv_block_spacing(&stdout);
}

#[test]
fn verbose_shows_debug() {
    let stdout = render("plain", &["--verbose"], &[]);
    assert!(stdout.contains("· config path: ./config.json"), "{stdout}");
}

#[test]
fn ascii_mode_replaces_symbols() {
    let stdout = render("ascii", &[], &[]);
    assert!(stdout.contains("* 依存関係を確認しています"), "{stdout}");
    assert!(stdout.contains("+ 設定を読み込みました"), "{stdout}");
    assert!(
        stdout.contains("! キャッシュが古いため再取得します"),
        "{stdout}"
    );
    assert!(stdout.contains("x 接続できませんでした"), "{stdout}");
    assert!(!stdout.contains('✓'), "{stdout}");
    assert!(!stdout.contains('•'), "{stdout}");
    assert!(stdout.contains("----------  ----  -----"), "{stdout}");
    assert!(!stdout.contains('─'), "{stdout}");
    assert!(stdout.contains("==> ビルド"), "{stdout}");
    assert!(
        stdout.contains("エラー: アップロードに失敗しました"),
        "{stdout}"
    );
    assert!(!stdout.contains("x エラー:"), "{stdout}");
    assert!(stdout.contains("--------------------"), "{stdout}");
    assert!(stdout.contains("x 2件中1件が失敗しました"), "{stdout}");
    assert_table_kv_block_spacing(&stdout);
}

#[test]
fn no_color_strips_ansi_and_keeps_symbols() {
    let stdout = render("rich", &[], &[("NO_COLOR", "1")]);
    assert!(
        !has_sgr(&stdout),
        "NO_COLOR must strip color and text decorations: {stdout:?}"
    );
    let visible = strip_rewrite(&stdout);
    assert!(visible.contains("✓ 設定を読み込みました"), "{visible}");
    assert!(visible.contains("• 依存関係を確認しています"), "{visible}");
    assert!(visible.contains("==> ビルド"), "{visible}");
    assert!(
        visible.contains("エラー: アップロードに失敗しました"),
        "{visible}"
    );
    assert!(visible.contains("────────────────────"), "{visible}");
}

fn has_sgr(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 2;
            while i < bytes.len() {
                let c = bytes[i];
                i += 1;
                if c.is_ascii_alphabetic() {
                    if c == b'm' {
                        return true;
                    }
                    break;
                }
            }
            continue;
        }
        i += 1;
    }
    false
}

#[test]
fn rich_mode_emits_color_when_forced() {
    let stdout = render("rich", &["--color", "always"], &[]);
    assert!(stdout.contains('\u{1b}'), "expected ANSI color: {stdout:?}");
}

#[test]
fn japanese_table_and_kv_align_by_display_width() {
    let stdout = render("plain", &[], &[]);
    let lines: Vec<&str> = stdout.lines().collect();
    let header = lines.iter().find(|l| l.contains("ターゲット")).unwrap();
    let ios = lines.iter().find(|l| l.contains("iOS")).unwrap();
    let macos = lines.iter().find(|l| l.contains("macOS")).unwrap();
    assert_eq!(
        column_starts(header),
        column_starts(ios),
        "header={header:?} ios={ios:?}"
    );
    assert_eq!(
        column_starts(ios),
        column_starts(macos),
        "ios={ios:?} macos={macos:?}"
    );

    let ver = lines.iter().find(|l| l.contains("バージョン")).unwrap();
    let dest = lines.iter().find(|l| l.contains("出力先")).unwrap();
    let ver_val = display_index(ver, "1.4.0");
    let dest_val = display_index(dest, "./dist");
    assert_eq!(ver_val, dest_val, "kv values not aligned: {ver:?} {dest:?}");

    let header_idx = lines.iter().position(|l| l.contains("ターゲット")).unwrap();
    let rule = lines[header_idx + 1];
    assert!(rule.contains('─'), "expected header rule, got {rule:?}");
    assert_eq!(
        column_starts(header),
        column_starts(rule),
        "header={header:?} rule={rule:?}"
    );
}

#[test]
fn table_and_kv_do_not_stack_blank_lines() {
    let input = r#"{"type":"schema","version":"0.1"}
{"type":"section","title":"結果"}
{"type":"table","columns":["名前","値"],"rows":[["A","1"]]}
{"type":"kv","items":[{"key":"出力先","value":"./dist"}]}
{"type":"summary","status":"success","message":"完了"}
"#;
    let out = run_tympan_stdin(&["--mode", "plain"], input);
    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let stdout = stdout_str(&out);
    assert!(
        !stdout.contains("\n\n\n"),
        "double blank lines found: {stdout:?}"
    );
    let lines: Vec<&str> = stdout.lines().collect();
    let section = lines.iter().position(|l| *l == "==> 結果").unwrap();
    assert_eq!(lines[section + 1], "", "{stdout}");
    assert!(lines[section + 2].contains("名前"), "{stdout}");
    let kv = lines.iter().position(|l| l.contains("出力先")).unwrap();
    assert_eq!(lines[kv - 1], "", "{stdout}");
    assert_eq!(lines[kv + 1], "", "{stdout}");
    let summary = lines.iter().position(|l| l.contains("✓ 完了")).unwrap();
    assert_eq!(lines[summary - 1], "────────────────────", "{stdout}");
    assert_eq!(lines[summary - 2], "", "{stdout}");
}

#[test]
fn rich_header_rule_is_dim_unless_no_color() {
    let dimmed = render("rich", &["--color", "always"], &[]);
    assert!(
        dimmed.contains("\u{1b}[2m") && dimmed.contains('─'),
        "expected dim header rule: {dimmed:?}"
    );

    let plain_rule = render("rich", &[], &[("NO_COLOR", "1")]);
    let visible = strip_rewrite(&plain_rule);
    assert!(visible.contains('─'), "{visible}");
    assert!(!has_sgr(&plain_rule), "{plain_rule:?}");
}

#[test]
fn rich_section_and_error_use_accent_styles() {
    let stdout = render("rich", &["--color", "always"], &[]);
    assert!(
        stdout.contains("\u{1b}[36m==>\u{1b}[0m"),
        "expected cyan ==>: {stdout:?}"
    );
    assert!(
        stdout.contains("\u{1b}[1mビルド\u{1b}[0m"),
        "expected bold section title: {stdout:?}"
    );
    assert!(
        stdout.contains("\u{1b}[31m\u{1b}[1mエラー:\u{1b}[0m"),
        "expected red bold error label: {stdout:?}"
    );
    assert!(
        stdout.contains("\u{1b}[2m────────────────────\u{1b}[0m"),
        "expected dim summary rule: {stdout:?}"
    );
}

fn assert_table_kv_block_spacing(stdout: &str) {
    let lines: Vec<&str> = stdout.lines().collect();
    let header = lines.iter().position(|l| l.contains("ターゲット")).unwrap();
    assert_eq!(
        lines[header - 1],
        "",
        "missing blank before table: {stdout}"
    );
    let last_row = lines.iter().position(|l| l.contains("macOS")).unwrap();
    assert_eq!(
        lines[last_row + 1],
        "",
        "missing blank after table: {stdout}"
    );
    let kv = lines.iter().position(|l| l.contains("バージョン")).unwrap();
    assert_eq!(lines[kv - 1], "", "missing blank before kv: {stdout}");
    let kv_end = lines.iter().position(|l| l.contains("出力先")).unwrap();
    assert_eq!(lines[kv_end + 1], "", "missing blank after kv: {stdout}");
    assert!(
        !stdout.contains("\n\n\n"),
        "double blank lines found: {stdout:?}"
    );
}

fn column_starts(line: &str) -> Vec<usize> {
    // After the two-space indent, measure display offsets of each cell start.
    let trimmed = line.strip_prefix("  ").unwrap_or(line);
    let mut starts = vec![0];
    let mut width = 0;
    let mut chars = trimmed.chars().peekable();
    let mut prev_space_run = false;
    while let Some(c) = chars.next() {
        let w = UnicodeWidthStr::width(c.to_string().as_str());
        if c == ' ' {
            if !prev_space_run {
                // look ahead: two spaces separate columns
            }
            prev_space_run = true;
        } else if prev_space_run {
            starts.push(width);
            prev_space_run = false;
        } else {
            prev_space_run = false;
        }
        width += w;
        let _ = chars.peek();
    }
    starts
}

fn display_index(line: &str, needle: &str) -> usize {
    let idx = line.find(needle).expect(needle);
    UnicodeWidthStr::width(&line[..idx])
}

fn strip_rewrite(s: &str) -> String {
    // Apply a simple model of rich-mode live-line clears so assertions see committed text.
    let mut lines: Vec<String> = Vec::new();
    let mut i = 0;
    let bytes = s.as_bytes();
    let mut current = String::new();
    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            let rest = &s[i..];
            if rest.starts_with("\u{1b}[1A\u{1b}[2K") {
                if !current.is_empty() {
                    current.clear();
                } else {
                    lines.pop();
                }
                i += "\u{1b}[1A\u{1b}[2K".len();
                continue;
            }
            if rest.starts_with("\u{1b}[2K") {
                current.clear();
                i += "\u{1b}[2K".len();
                continue;
            }
            // skip other CSI
            i += 2;
            while i < bytes.len() {
                let c = bytes[i];
                i += 1;
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        let ch = s[i..].chars().next().unwrap();
        i += ch.len_utf8();
        if ch == '\n' {
            lines.push(std::mem::take(&mut current));
        } else if ch != '\r' {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines.join("\n")
}
