mod common;

use common::*;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const SAMPLE: &str = include_str!("fixtures/sample.ndjson");
const BAD: &str = include_str!("fixtures/bad.ndjson");

fn golden_dir() -> PathBuf {
    repo_root().join("tests/golden")
}

fn assert_golden(name: &str, stdout: &[u8], stderr: &[u8], code: i32) {
    let dir = golden_dir();
    let expect_out = fs::read(dir.join(format!("{name}.stdout"))).unwrap();
    let expect_err = fs::read(dir.join(format!("{name}.stderr"))).unwrap();
    let expect_code: i32 = String::from_utf8(fs::read(dir.join(format!("{name}.exit"))).unwrap())
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert_eq!(
        stdout,
        expect_out,
        "{name} stdout mismatch\nGOT:\n{}\nWANT:\n{}",
        String::from_utf8_lossy(stdout),
        String::from_utf8_lossy(&expect_out)
    );
    assert_eq!(
        stderr,
        expect_err,
        "{name} stderr mismatch\nGOT:\n{}\nWANT:\n{}",
        String::from_utf8_lossy(stderr),
        String::from_utf8_lossy(&expect_err)
    );
    assert_eq!(code, expect_code, "{name} exit code");
}

fn run_case(name: &str, args: &[&str], stdin: Option<&str>, env: &[(&str, &str)]) {
    let mut cmd = Command::new(bin());
    cmd.args(args)
        .env("COLUMNS", "80")
        .env("LANG", "en_US.UTF-8")
        .env("LC_ALL", "en_US.UTF-8")
        .env_remove("NO_COLOR")
        .env_remove("CI")
        .env_remove("CLICOLOR_FORCE")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if stdin.is_some() {
        cmd.stdin(Stdio::piped());
    }
    for (k, v) in env {
        cmd.env(k, v);
    }
    let mut child = cmd.spawn().unwrap();
    if let Some(input) = stdin {
        use std::io::Write;
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert_golden(
        name,
        &out.stdout,
        &out.stderr,
        out.status.code().unwrap_or(-1),
    );
}

#[test]
fn golden_cli_and_render_modes() {
    run_case("help", &["--help"], None, &[]);
    run_case("plain", &["--mode", "plain"], Some(SAMPLE), &[]);
    run_case("ascii", &["--mode", "ascii"], Some(SAMPLE), &[]);
    run_case(
        "verbose_plain",
        &["--mode", "plain", "--verbose"],
        Some(SAMPLE),
        &[],
    );
    run_case(
        "rich_color",
        &["--mode", "rich", "--color", "always"],
        Some(SAMPLE),
        &[],
    );
    run_case(
        "nocolor_rich",
        &["--mode", "rich"],
        Some(SAMPLE),
        &[("NO_COLOR", "1")],
    );
    run_case(
        "plain_color_never",
        &["--mode", "plain", "--color", "never"],
        Some(SAMPLE),
        &[],
    );
    run_case(
        "plain_warnings_json",
        &["--mode", "plain", "--warnings", "json"],
        Some(BAD),
        &[],
    );
}

#[test]
fn golden_validate_and_text() {
    let sample = write_temp("golden-sample.ndjson", SAMPLE);
    let bad = write_temp("golden-bad.ndjson", BAD);
    run_case(
        "validate_ok_json",
        &["validate", sample.to_str().unwrap(), "--exit-code", "1"],
        None,
        &[],
    );
    run_case(
        "validate_bad_json",
        &["validate", bad.to_str().unwrap(), "--exit-code", "1"],
        None,
        &[],
    );
    run_case(
        "validate_bad_text",
        &[
            "validate",
            bad.to_str().unwrap(),
            "--exit-code",
            "1",
            "--format",
            "text",
        ],
        None,
        &[],
    );
    run_case("validate_usage", &["validate"], None, &[]);
    run_case(
        "validate_missing",
        &["validate", "/no/such/tympan.ndjson", "--exit-code", "0"],
        None,
        &[],
    );
    run_case("text", &["text"], Some("hello \"world\"\nslash\\\n"), &[]);
    run_case(
        "text_source",
        &["text", "--source", "stderr"],
        Some("clang: warning\n"),
        &[],
    );
}

#[test]
fn golden_run_wrapper() {
    let bad = write_temp("golden-run-bad.ndjson", BAD);
    let bad_sh = write_temp(
        "golden-bad.sh",
        &format!("#!/bin/sh\ncat {}\n", bad.display()),
    );
    let ok_sh = write_temp(
        "golden-ok.sh",
        "#!/bin/sh\nprintf '%s\\n' '{\"type\":\"schema\",\"version\":\"0.1\"}' '{\"type\":\"summary\",\"status\":\"success\",\"message\":\"done\"}'\n",
    );
    let fail_sh = write_temp(
        "golden-fail.sh",
        "#!/bin/sh\nprintf '%s\\n' '{\"type\":\"schema\",\"version\":\"0.1\"}' '{\"type\":\"summary\",\"status\":\"failed\",\"cause\":\"x\",\"next_action\":\"y\"}'\nexit 7\n",
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for path in [&bad_sh, &ok_sh, &fail_sh] {
            let mut perms = fs::metadata(path).unwrap().permissions();
            perms.set_mode(0o755);
            fs::set_permissions(path, perms).unwrap();
        }
    }
    run_case(
        "run_bad",
        &["--mode", "plain", "run", "--", bad_sh.to_str().unwrap()],
        None,
        &[],
    );
    run_case(
        "run_ok",
        &["--mode", "plain", "run", "--", ok_sh.to_str().unwrap()],
        None,
        &[],
    );
    run_case(
        "run_fail7",
        &["--mode", "plain", "run", "--", fail_sh.to_str().unwrap()],
        None,
        &[],
    );
}
