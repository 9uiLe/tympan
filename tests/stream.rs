mod common;

use common::*;

const SAMPLE: &str = include_str!("fixtures/sample.ndjson");

#[test]
fn validate_file_and_stdin_match() {
    let path = write_temp("stream-sample.ndjson", SAMPLE);
    let file_out = run_tympan(&["validate", path.to_str().unwrap(), "--exit-code", "1"]);
    let stdin_out = run_tympan_stdin(&["validate", "-", "--exit-code", "1"], SAMPLE);
    assert_eq!(file_out.status.code(), stdin_out.status.code());
    assert_eq!(file_out.stdout, stdin_out.stdout);
    assert_eq!(file_out.stderr, stdin_out.stderr);
}

#[test]
fn crlf_validate_matches_lf() {
    let lf = SAMPLE.replace("\r\n", "\n");
    let crlf = lf.replace('\n', "\r\n");
    let lf_path = write_temp("stream-lf.ndjson", &lf);
    let crlf_path = write_temp("stream-crlf.ndjson", &crlf);
    let lf_out = run_tympan(&["validate", lf_path.to_str().unwrap(), "--exit-code", "1"]);
    let crlf_out = run_tympan(&["validate", crlf_path.to_str().unwrap(), "--exit-code", "1"]);
    assert_eq!(lf_out.status.code(), crlf_out.status.code());
    assert_eq!(lf_out.stdout, crlf_out.stdout);
}

#[test]
fn render_plain_is_stable_for_sample_fixture() {
    let out = run_tympan_stdin(&["--mode", "plain"], SAMPLE);
    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let again = run_tympan_stdin(&["--mode", "plain"], SAMPLE);
    assert_eq!(out.stdout, again.stdout);
}
