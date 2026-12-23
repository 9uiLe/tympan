mod common;

use common::*;
use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};

fn emit_stream(lang_cmd: &[&str]) -> String {
    let mut cmd = Command::new(lang_cmd[0]);
    cmd.args(&lang_cmd[1..])
        .env("PATH", path_with_bin())
        .env_remove("TYMPAN_PROGRESS")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let out = cmd.output().expect("run example");
    assert!(
        out.status.success(),
        "example failed: {} {}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn render_plain(ndjson: &str) -> String {
    let out = run_tympan_stdin(&["--mode", "plain"], ndjson);
    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    stdout_str(&out)
}

#[test]
fn shell_python_node_emit_identical_rendered_output() {
    let sh = examples_dir().join("sample.sh");
    let py = examples_dir().join("sample.py");
    let js = examples_dir().join("sample.js");

    let sh_out = emit_stream(&["bash", sh.to_str().unwrap()]);
    let py_out = emit_stream(&["python3", py.to_str().unwrap()]);
    let js_out = emit_stream(&["node", js.to_str().unwrap()]);

    assert_eq!(sh_out, py_out, "shell vs python NDJSON differs");
    assert_eq!(py_out, js_out, "python vs node NDJSON differs");

    let rendered_sh = render_plain(&sh_out);
    let rendered_py = render_plain(&py_out);
    let rendered_js = render_plain(&js_out);
    assert_eq!(rendered_sh, rendered_py);
    assert_eq!(rendered_py, rendered_js);
    assert!(rendered_sh.contains("ターゲット"), "{rendered_sh}");
    assert!(rendered_sh.contains("バージョン"), "{rendered_sh}");
    assert!(rendered_sh.contains("external: hello"), "{rendered_sh}");
    assert!(
        rendered_sh.contains("external: \"quoted\" and \\ slash"),
        "{rendered_sh}"
    );

    let path = write_temp("examples-valid.ndjson", &sh_out);
    let validate = run_tympan(&["validate", path.to_str().unwrap(), "--exit-code", "0"]);
    assert_eq!(validate.status.code(), Some(0), "{}", stdout_str(&validate));
}

#[test]
fn examples_flush_first_line_before_exit() {
    check_flush(&["bash", examples_dir().join("flush.sh").to_str().unwrap()]);
    check_flush(&["python3", examples_dir().join("flush.py").to_str().unwrap()]);
    check_flush(&["node", examples_dir().join("flush.js").to_str().unwrap()]);
}

fn check_flush(cmd: &[&str]) {
    let mut child = Command::new(cmd[0])
        .args(&cmd[1..])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);
    let mut first = String::new();
    let n = reader.read_line(&mut first).unwrap();
    assert!(n > 0, "{} produced no first line", cmd[0]);
    assert!(
        first.contains("\"schema\""),
        "{} first line: {first}",
        cmd[0]
    );
    assert!(
        !first.contains("\"summary\""),
        "{} first read already included the summary: {first}",
        cmd[0]
    );
    // Interpreter startup can take hundreds of milliseconds on a loaded CI
    // runner, so this does not use a wall-clock budget. The examples write the
    // schema line, wait, then write the summary. If the first line was flushed,
    // BufReader holds only that line. If stdout was block-buffered until exit,
    // the later summary is already sitting in the same read.
    let buffered = String::from_utf8_lossy(reader.buffer());
    assert!(
        !buffered.contains("\"summary\""),
        "{} delivered the summary with the first line; stdout was likely buffered until exit: {buffered}",
        cmd[0]
    );
    let mut rest = String::new();
    reader.read_to_string(&mut rest).unwrap();
    let status = child.wait().unwrap();
    assert!(status.success(), "{} failed: {status}", cmd[0]);
    assert!(
        rest.contains("\"summary\""),
        "{} remaining output: {rest}",
        cmd[0]
    );
}

#[test]
fn wrapped_examples_set_progress_and_still_match() {
    let sh = examples_dir().join("sample.sh");
    let py = examples_dir().join("sample.py");
    let js = examples_dir().join("sample.js");
    let path = path_with_bin();

    let render = |script: &str, runner: &str| {
        let out = Command::new(bin())
            .args(["--mode", "plain", "run", "--", runner, script])
            .env("PATH", &path)
            .env("COLUMNS", "80")
            .env_remove("CI")
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
        stdout_str(&out)
    };

    let a = render(sh.to_str().unwrap(), "bash");
    let b = render(py.to_str().unwrap(), "python3");
    let c = render(js.to_str().unwrap(), "node");
    assert_eq!(a, b);
    assert_eq!(b, c);
}
