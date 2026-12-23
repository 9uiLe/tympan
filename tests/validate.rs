mod common;

use common::*;
use serde_json::Value;

const VALID: &str = r#"{"type":"schema","version":"0.1"}
{"type":"status","level":"success","message":"設定を読み込みました"}
{"type":"summary","status":"success","message":"すべて完了しました"}
"#;

#[test]
fn valid_stream_exits_0() {
    let path = write_temp("valid.ndjson", VALID);
    let out = run_tympan(&["validate", path.to_str().unwrap(), "--exit-code", "0"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr_str(&out));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["type"], "validation_result");
    assert_eq!(v["valid"], true);
    assert_eq!(v["schema_version"], "0.1");
    assert!(v["errors"].as_array().unwrap().is_empty());
}

#[test]
fn warnings_only_still_exit_0() {
    let path = write_temp("warn.ndjson", VALID);
    let err_path = write_temp("warn.stderr", "clang: warning\n");
    let out = run_tympan(&[
        "validate",
        path.to_str().unwrap(),
        "--exit-code",
        "0",
        "--stderr",
        err_path.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", stdout_str(&out));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["valid"], true);
    assert_eq!(v["warnings"][0]["code"], "stderr_plain_text");
}

#[test]
fn invalid_stream_exits_1() {
    let body = r#"{"type":"section","title":"ビルド"}
{"type":"status","level":"success"}
warning: deprecated option used
{"type":"status","level":"ok","message":"完了"}
{"type":"summary","status":"failed","message":"失敗しました"}
"#;
    let path = write_temp("invalid.ndjson", body);
    let out = run_tympan(&["validate", path.to_str().unwrap(), "--exit-code", "1"]);
    assert_eq!(out.status.code(), Some(1));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["valid"], false);
    let codes: Vec<&str> = v["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"missing_schema"), "{codes:?}");
    assert!(codes.contains(&"missing_required"), "{codes:?}");
    assert!(codes.contains(&"plain_text"), "{codes:?}");
    assert!(codes.contains(&"invalid_enum"), "{codes:?}");
}

#[test]
fn usage_error_exits_2() {
    let out = run_tympan(&["validate"]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn missing_file_exits_2() {
    let out = run_tympan(&["validate", "/no/such/tympan.ndjson", "--exit-code", "0"]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn unknown_field_is_violation() {
    let body = r#"{"type":"schema","version":"0.1"}
{"type":"status","level":"info","message":"ok","msg":"typo"}
{"type":"summary","status":"success"}
"#;
    let path = write_temp("unknown.ndjson", body);
    let out = run_tympan(&["validate", path.to_str().unwrap(), "--exit-code", "0"]);
    assert_eq!(out.status.code(), Some(1));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["errors"][0]["code"], "unknown_field");
}

#[test]
fn exit_status_mismatch() {
    let path = write_temp("mismatch.ndjson", VALID);
    let out = run_tympan(&["validate", path.to_str().unwrap(), "--exit-code", "1"]);
    assert_eq!(out.status.code(), Some(1));
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    let codes: Vec<&str> = v["errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"exit_status_mismatch"), "{codes:?}");
}

#[test]
fn format_text_is_human_readable() {
    let path = write_temp("valid-text.ndjson", VALID);
    let out = run_tympan(&[
        "validate",
        path.to_str().unwrap(),
        "--exit-code",
        "0",
        "--format",
        "text",
    ]);
    assert_eq!(out.status.code(), Some(0));
    assert!(stdout_str(&out).contains("検証に成功"));
}

#[test]
fn fixtures_match_json_schema_crate() {
    let schema_text =
        std::fs::read_to_string(repo_root().join("schema/event-0.1.schema.json")).unwrap();
    let schema: Value = serde_json::from_str(&schema_text).unwrap();
    let validator = jsonschema::validator_for(&schema).expect("compile schema");

    let valid_events = [
        r#"{"type":"schema","version":"0.1"}"#,
        r#"{"type":"status","level":"info","message":"依存関係を確認しています"}"#,
        r#"{"type":"section","title":"ビルド"}"#,
        r#"{"type":"step","id":"build","state":"start","message":"コンパイル中"}"#,
        r#"{"type":"step","id":"build","state":"done","status":"success","duration_ms":4200}"#,
        r#"{"type":"list","items":["README.md"],"ordered":true}"#,
        r#"{"type":"table","columns":["ターゲット","結果"],"rows":[["iOS","成功"]]}"#,
        r#"{"type":"kv","items":[{"key":"バージョン","value":"1.4.0"}]}"#,
        r#"{"type":"text","text":"warning: deprecated option used","source":"stdout"}"#,
        r#"{"type":"error","message":"失敗","cause":"期限切れ","next_action":"再ログイン"}"#,
        r#"{"type":"summary","status":"failed","cause":"期限切れ","next_action":"再ログイン"}"#,
    ];
    for raw in valid_events {
        let instance: Value = serde_json::from_str(raw).unwrap();
        assert!(
            validator.is_valid(&instance),
            "expected valid: {raw} {:?}",
            validator.iter_errors(&instance).collect::<Vec<_>>()
        );
    }

    let invalid_events = [
        r#"{"type":"status","level":"success"}"#,
        r#"{"type":"status","level":"ok","message":"完了"}"#,
        r#"{"type":"step","state":"start","message":"コンパイル中"}"#,
        r#"{"type":"step","id":"build","state":"done"}"#,
        r#"{"type":"summary","status":"failed","message":"失敗"}"#,
        r#"{"type":"status","level":"info","message":"ok","msg":"x"}"#,
    ];
    for raw in invalid_events {
        let instance: Value = serde_json::from_str(raw).unwrap();
        assert!(!validator.is_valid(&instance), "expected invalid: {raw}");
    }
}
