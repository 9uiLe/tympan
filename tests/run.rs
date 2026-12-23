mod common;

use common::*;
use std::process::Command;

#[test]
fn run_keeps_stdout_clean_and_warns_on_stderr() {
    let script = write_temp(
        "bad.sh",
        r#"#!/bin/sh
printf '%s\n' '{"type":"section","title":"ビルド"}'
printf '%s\n' 'warning: deprecated option used'
printf '%s\n' '{"type":"summary","status":"success"}'
"#,
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&script).unwrap().permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&script, perms).unwrap();
    }
    let out = run_tympan(&["--mode", "plain", "run", "--", script.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let stdout = stdout_str(&out);
    let stderr = stderr_str(&out);
    assert!(
        !stdout.contains("tympan:"),
        "warnings leaked into stdout: {stdout}"
    );
    assert!(stdout.contains("ビルド"), "{stdout}");
    assert!(
        stdout.contains("warning: deprecated option used"),
        "{stdout}"
    );
    assert!(stderr.contains("tympan: 警告"), "{stderr}");
    assert!(stderr.contains("JSON ではない行があります"), "{stderr}");
}

#[test]
fn run_preserves_zero_and_nonzero_exit() {
    let ok = run_tympan(&[
        "--mode",
        "plain",
        "run",
        "--",
        "sh",
        "-c",
        r#"printf '%s\n' '{"type":"schema","version":"0.1"}' '{"type":"summary","status":"success"}'"#,
    ]);
    assert_eq!(ok.status.code(), Some(0), "{}", stderr_str(&ok));

    let fail = run_tympan(&[
        "--mode",
        "plain",
        "run",
        "--",
        "sh",
        "-c",
        r#"printf '%s\n' '{"type":"schema","version":"0.1"}' '{"type":"summary","status":"failed","cause":"x","next_action":"y"}'; exit 7"#,
    ]);
    assert_eq!(fail.status.code(), Some(7), "{}", stderr_str(&fail));
}

#[test]
fn run_preserves_signal_exit() {
    let out = run_tympan(&[
        "--mode",
        "plain",
        "run",
        "--",
        "sh",
        "-c",
        r#"printf '%s\n' '{"type":"schema","version":"0.1"}'; kill -TERM $$"#,
    ]);
    assert_eq!(out.status.code(), Some(128 + 15), "{}", stderr_str(&out));
}

#[test]
fn run_sets_tympan_progress() {
    let out = run_tympan(&[
        "--mode",
        "plain",
        "run",
        "--",
        "sh",
        "-c",
        r#"printf '%s\n' '{"type":"schema","version":"0.1"}'
printf '{"type":"text","text":"PROGRESS=%s"}\n' "${TYMPAN_PROGRESS:-unset}"
printf '%s\n' '{"type":"summary","status":"success"}'"#,
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    assert!(
        stdout_str(&out).contains("PROGRESS=1"),
        "{}",
        stdout_str(&out)
    );
}

#[test]
fn pipe_mode_renders_stdin() {
    let input = "{\"type\":\"schema\",\"version\":\"0.1\"}\n{\"type\":\"status\",\"level\":\"success\",\"message\":\"ok\"}\n{\"type\":\"summary\",\"status\":\"success\",\"message\":\"done\"}\n";
    let out = run_tympan_stdin(&["--mode", "plain"], input);
    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let stdout = stdout_str(&out);
    assert!(stdout.contains("✓ ok") || stdout.contains("ok"), "{stdout}");
    assert!(stdout.contains("done"), "{stdout}");
}

#[test]
fn text_helper_escapes_json() {
    let out = run_tympan_stdin(&["text"], "hello \"world\"\nslash\\\n");
    assert_eq!(out.status.code(), Some(0));
    let stdout = stdout_str(&out);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2);
    let v: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(v["type"], "text");
    assert_eq!(v["text"], "hello \"world\"");
    let v2: serde_json::Value = serde_json::from_str(lines[1]).unwrap();
    assert_eq!(v2["text"], "slash\\");
}

#[test]
fn format_problems_do_not_change_run_exit_code() {
    let out = run_tympan(&[
        "--mode",
        "plain",
        "run",
        "--",
        "sh",
        "-c",
        "echo not-json; exit 3",
    ]);
    assert_eq!(out.status.code(), Some(3));
}

#[test]
fn unwrapped_direct_run_has_no_tympan_warnings() {
    // Direct execution is just the script; this asserts the helper contract.
    let output = Command::new("sh")
        .arg("-c")
        .arg(r#"printf '%s\n' '{"type":"schema","version":"0.1"}' 'plain'"#)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("tympan: 警告"));
}
