mod common;

use common::*;

#[test]
fn help_and_version_exit_0() {
    for args in [
        &["--help"][..],
        &["-h"],
        &["run", "--help"],
        &["validate", "-h"],
        &["text", "--help"],
    ] {
        let out = run_tympan(args);
        assert_eq!(out.status.code(), Some(0), "{args:?} {}", stderr_str(&out));
        assert!(stdout_str(&out).contains("tympan"), "{}", stdout_str(&out));
        assert!(stderr_str(&out).is_empty(), "{}", stderr_str(&out));
    }
    for args in [&["--version"][..], &["-V"]] {
        let out = run_tympan(args);
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(stdout_str(&out), "tympan 0.1.0\n");
    }
}

#[test]
fn usage_errors_exit_2() {
    for args in [
        &["validate"][..],
        &["run"],
        &["run", "--"],
        &["--unknown"],
        &["--mode"],
        &["--mode", "PLAIN"],
        &["validate", "--exit-code", "abc"],
        &["text", "extra"],
        &["help"],
        &["--exit-code", "0"],
    ] {
        let out = run_tympan(args);
        assert_eq!(out.status.code(), Some(2), "{args:?} {}", stderr_str(&out));
        assert!(stderr_str(&out).contains("tympan:"), "{}", stderr_str(&out));
        assert!(stdout_str(&out).is_empty(), "{}", stdout_str(&out));
    }
}

#[test]
fn run_double_dash_passes_help_to_child() {
    let out = run_tympan(&["--mode", "plain", "run", "--", "echo", "--help"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let stdout = stdout_str(&out);
    assert!(
        stdout.contains("Usage: echo") || stdout.contains("echo"),
        "{stdout}"
    );
}

#[test]
fn global_mode_works_after_validate() {
    let path = write_temp(
        "cli-valid.ndjson",
        "{\"type\":\"schema\",\"version\":\"0.1\"}\n{\"type\":\"summary\",\"status\":\"success\"}\n",
    );
    let out = run_tympan(&[
        "validate",
        path.to_str().unwrap(),
        "--exit-code",
        "0",
        "--mode",
        "plain",
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout_str(&out));
}
