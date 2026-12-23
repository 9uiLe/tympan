//! Lightweight argv parser. Help and usage errors are intentionally short;
//! the accepted commands, options, and exit codes match the previous CLI.

use std::path::PathBuf;

use crate::render::{ColorWhen, Mode, WarningsFormat};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cli {
    pub mode: Option<Mode>,
    pub color: ColorWhen,
    pub verbose: bool,
    pub warnings: WarningsFormat,
    pub progress_lines: bool,
    pub command: Option<Command>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Run {
        record: Option<PathBuf>,
        command: Vec<String>,
    },
    Validate {
        file: Option<PathBuf>,
        exit_code: i32,
        stderr: Option<PathBuf>,
        format: OutputFormat,
    },
    Text {
        source: Option<TextSource>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputFormat {
    Json,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextSource {
    Stdout,
    Stderr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseResult {
    Cli(Cli),
    Help(HelpTopic),
    Version,
    Error(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HelpTopic {
    Root,
    Run,
    Validate,
    Text,
}

pub fn parse<I, S>(args: I) -> ParseResult
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args.into_iter().map(|s| s.as_ref().to_string()).collect();
    match parse_inner(&args) {
        Ok(result) => result,
        Err(msg) => ParseResult::Error(msg),
    }
}

pub fn help_text(topic: HelpTopic) -> &'static str {
    match topic {
        HelpTopic::Root => ROOT_HELP,
        HelpTopic::Run => RUN_HELP,
        HelpTopic::Validate => VALIDATE_HELP,
        HelpTopic::Text => TEXT_HELP,
    }
}

pub fn version_text() -> &'static str {
    "tympan 0.1.0\n"
}

const ROOT_HELP: &str = "\
tympan — ターミナル出力を統一するデザインハーネス

使い方:
  tympan [オプション]                  パイプした NDJSON を描画する
  tympan [オプション] run [runオプション] -- コマンド [引数...]
  tympan [オプション] validate --exit-code 終了コード [ファイル]
  tympan [オプション] text [--source stdout|stderr]

コマンド:
  run       コマンドを子プロセスとして起動し、イベントを描画する
  validate  保存した NDJSON をスキーマと出力全体の規則で検証する
  text      標準入力の各行を text イベントに包む

オプション:
  --mode rich|plain|ascii      表示モード
  --color auto|always|never    色の付け方 (既定: auto)
  -v, --verbose                debug イベントを表示する
  --warnings text|json         警告の形式 (既定: text)
  --progress-lines             plain でも progress を一定間隔で出す
  -h, --help                   ヘルプを表示する
  -V, --version                バージョンを表示する
";

const RUN_HELP: &str = "\
tympan run — コマンドを子プロセスとして起動し、イベントを描画する

使い方:
  tympan [オプション] run [--record ファイル] -- コマンド [引数...]
  tympan [オプション] run [--record ファイル] コマンド [引数...]

`--` のあと、または最初のコマンド名以降は子プロセスへそのまま渡します。
`--record` は描画前の stdout イベント列を保存します。
";

const VALIDATE_HELP: &str = "\
tympan validate — 保存した NDJSON をスキーマと出力全体の規則で検証する

使い方:
  tympan validate --exit-code 終了コード [ファイル] [--stderr ファイル] [--format json|text]

  --exit-code  スクリプトの終了コード (必須)
  --stderr     保存した stderr ファイル
  --format     結果の形式 json|text (既定: json)
  ファイル     検証する stdout。省略時と `-` は標準入力

終了コード: 0 問題なし、1 違反あり、2 入力または使い方の誤り
";

const TEXT_HELP: &str = "\
tympan text — 標準入力の各行を text イベントに包む

使い方:
  tympan text [--source stdout|stderr]
";

fn parse_inner(args: &[String]) -> Result<ParseResult, String> {
    let mut cli = Cli {
        mode: None,
        color: ColorWhen::Auto,
        verbose: false,
        warnings: WarningsFormat::Text,
        progress_lines: false,
        command: None,
    };
    let mut run_record: Option<PathBuf> = None;
    let mut run_command: Vec<String> = Vec::new();
    let mut validate_file: Option<PathBuf> = None;
    let mut validate_exit: Option<i32> = None;
    let mut validate_stderr: Option<PathBuf> = None;
    let mut validate_format = OutputFormat::Json;
    let mut text_source: Option<TextSource> = None;
    let mut help_requested = false;
    let mut version_requested = false;
    let mut i = 0usize;
    let mut run_passthrough = false;

    while i < args.len() {
        let arg = args[i].as_str();

        if run_passthrough {
            run_command.push(args[i].clone());
            i += 1;
            continue;
        }

        if arg == "--" {
            match cli.command {
                Some(Command::Run { .. }) => {
                    run_passthrough = true;
                    i += 1;
                    continue;
                }
                _ => return Err("使い方の誤り: `--` は run のコマンドの前にだけ置けます".into()),
            }
        }

        if arg == "-h" || arg == "--help" {
            help_requested = true;
            i += 1;
            continue;
        }
        if arg == "-V" || arg == "--version" {
            version_requested = true;
            i += 1;
            continue;
        }

        if let Some(cluster) = short_cluster(arg) {
            for ch in cluster.chars() {
                match ch {
                    'h' => help_requested = true,
                    'V' => version_requested = true,
                    'v' => cli.verbose = true,
                    other => {
                        return Err(format!("不明なオプション: -{other}"));
                    }
                }
            }
            i += 1;
            continue;
        }

        if let Some(long) = arg.strip_prefix("--") {
            let (name, attached) = split_long(long);
            match name {
                "mode" => {
                    cli.mode = Some(parse_mode(&require_value(name, attached, args, &mut i)?)?);
                }
                "color" => {
                    cli.color = parse_color(&require_value(name, attached, args, &mut i)?)?;
                }
                "verbose" => {
                    reject_attached(name, attached)?;
                    cli.verbose = true;
                }
                "warnings" => {
                    cli.warnings = parse_warnings(&require_value(name, attached, args, &mut i)?)?;
                }
                "progress-lines" => {
                    reject_attached(name, attached)?;
                    cli.progress_lines = true;
                }
                "record" => {
                    ensure_command(&cli, "run", name)?;
                    run_record = Some(PathBuf::from(require_value(name, attached, args, &mut i)?));
                }
                "exit-code" => {
                    ensure_command(&cli, "validate", name)?;
                    let raw = require_value(name, attached, args, &mut i)?;
                    validate_exit = Some(parse_i32("--exit-code", &raw)?);
                }
                "stderr" => {
                    ensure_command(&cli, "validate", name)?;
                    validate_stderr =
                        Some(PathBuf::from(require_value(name, attached, args, &mut i)?));
                }
                "format" => {
                    ensure_command(&cli, "validate", name)?;
                    validate_format = parse_format(&require_value(name, attached, args, &mut i)?)?;
                }
                "source" => {
                    ensure_command(&cli, "text", name)?;
                    text_source =
                        Some(parse_source(&require_value(name, attached, args, &mut i)?)?);
                }
                other => return Err(format!("不明なオプション: --{other}")),
            }
            i += 1;
            continue;
        }

        if arg.starts_with('-') && arg != "-" {
            return Err(format!("不明なオプション: {arg}"));
        }

        match &cli.command {
            None => match arg {
                "run" => {
                    cli.command = Some(Command::Run {
                        record: None,
                        command: Vec::new(),
                    });
                }
                "validate" => {
                    cli.command = Some(Command::Validate {
                        file: None,
                        exit_code: 0,
                        stderr: None,
                        format: OutputFormat::Json,
                    });
                }
                "text" => {
                    cli.command = Some(Command::Text { source: None });
                }
                other => return Err(format!("不明なコマンド: {other}")),
            },
            Some(Command::Run { .. }) => {
                run_command.push(args[i].clone());
                run_passthrough = true;
            }
            Some(Command::Validate { .. }) => {
                if validate_file.is_some() {
                    return Err(format!("余分な引数: {arg}"));
                }
                validate_file = Some(PathBuf::from(arg));
            }
            Some(Command::Text { .. }) => {
                return Err(format!("余分な引数: {arg}"));
            }
        }
        i += 1;
    }

    if help_requested {
        let topic = match cli.command {
            Some(Command::Run { .. }) => HelpTopic::Run,
            Some(Command::Validate { .. }) => HelpTopic::Validate,
            Some(Command::Text { .. }) => HelpTopic::Text,
            None => HelpTopic::Root,
        };
        return Ok(ParseResult::Help(topic));
    }
    if version_requested {
        return Ok(ParseResult::Version);
    }

    if let Some(Command::Run { .. }) = cli.command {
        if run_command.is_empty() {
            return Err(
                "run には実行するコマンドが必要です。使い方: tympan run -- <cmd> [args...]".into(),
            );
        }
        cli.command = Some(Command::Run {
            record: run_record,
            command: run_command,
        });
    }
    if let Some(Command::Validate { .. }) = cli.command {
        let Some(exit_code) = validate_exit else {
            return Err("validate には --exit-code が必要です。使い方: tympan validate --exit-code <終了コード> [ファイル]".into());
        };
        cli.command = Some(Command::Validate {
            file: validate_file,
            exit_code,
            stderr: validate_stderr,
            format: validate_format,
        });
    }
    if let Some(Command::Text { .. }) = cli.command {
        cli.command = Some(Command::Text {
            source: text_source,
        });
    }

    Ok(ParseResult::Cli(cli))
}

fn short_cluster(arg: &str) -> Option<&str> {
    if arg.starts_with("--") || !arg.starts_with('-') || arg.len() < 2 {
        return None;
    }
    let rest = &arg[1..];
    if rest.chars().all(|c| c.is_ascii_alphabetic()) {
        Some(rest)
    } else {
        None
    }
}

fn split_long(long: &str) -> (&str, Option<&str>) {
    match long.split_once('=') {
        Some((name, value)) => (name, Some(value)),
        None => (long, None),
    }
}

fn require_value(
    name: &str,
    attached: Option<&str>,
    args: &[String],
    i: &mut usize,
) -> Result<String, String> {
    if let Some(value) = attached {
        if value.is_empty() {
            return Err(format!("--{name} には値が必要です"));
        }
        return Ok(value.to_string());
    }
    let next = args.get(*i + 1).map(String::as_str);
    match next {
        Some(value) if value != "--" && !is_option_token(value) => {
            *i += 1;
            Ok(value.to_string())
        }
        Some(value) if looks_like_negative_number(value) && name == "exit-code" => {
            *i += 1;
            Ok(value.to_string())
        }
        _ => Err(format!("--{name} には値が必要です")),
    }
}

fn is_option_token(value: &str) -> bool {
    value.starts_with('-') && value != "-"
}

fn looks_like_negative_number(value: &str) -> bool {
    value.starts_with('-') && value[1..].chars().all(|c| c.is_ascii_digit()) && value.len() > 1
}

fn reject_attached(name: &str, attached: Option<&str>) -> Result<(), String> {
    if attached.is_some() {
        Err(format!("--{name} は値を取りません"))
    } else {
        Ok(())
    }
}

fn ensure_command(cli: &Cli, expected: &str, flag: &str) -> Result<(), String> {
    let current = match &cli.command {
        Some(Command::Run { .. }) => "run",
        Some(Command::Validate { .. }) => "validate",
        Some(Command::Text { .. }) => "text",
        None => "",
    };
    if current == expected {
        Ok(())
    } else {
        Err(format!("--{flag} は {expected} でのみ使えます"))
    }
}

fn parse_mode(value: &str) -> Result<Mode, String> {
    match value {
        "rich" => Ok(Mode::Rich),
        "plain" => Ok(Mode::Plain),
        "ascii" => Ok(Mode::Ascii),
        other => Err(format!(
            "--mode の値が不正です: {other} (rich, plain, ascii)"
        )),
    }
}

fn parse_color(value: &str) -> Result<ColorWhen, String> {
    match value {
        "auto" => Ok(ColorWhen::Auto),
        "always" => Ok(ColorWhen::Always),
        "never" => Ok(ColorWhen::Never),
        other => Err(format!(
            "--color の値が不正です: {other} (auto, always, never)"
        )),
    }
}

fn parse_warnings(value: &str) -> Result<WarningsFormat, String> {
    match value {
        "text" => Ok(WarningsFormat::Text),
        "json" => Ok(WarningsFormat::Json),
        other => Err(format!("--warnings の値が不正です: {other} (text, json)")),
    }
}

fn parse_format(value: &str) -> Result<OutputFormat, String> {
    match value {
        "json" => Ok(OutputFormat::Json),
        "text" => Ok(OutputFormat::Text),
        other => Err(format!("--format の値が不正です: {other} (json, text)")),
    }
}

fn parse_source(value: &str) -> Result<TextSource, String> {
    match value {
        "stdout" => Ok(TextSource::Stdout),
        "stderr" => Ok(TextSource::Stderr),
        other => Err(format!("--source の値が不正です: {other} (stdout, stderr)")),
    }
}

fn parse_i32(flag: &str, value: &str) -> Result<i32, String> {
    value
        .parse()
        .map_err(|_| format!("{flag} の値が不正です: {value}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cli(args: &[&str]) -> Cli {
        match parse(args.iter().copied()) {
            ParseResult::Cli(cli) => cli,
            other => panic!("expected cli, got {other:?} for {args:?}"),
        }
    }

    fn err(args: &[&str]) -> String {
        match parse(args.iter().copied()) {
            ParseResult::Error(msg) => msg,
            other => panic!("expected error, got {other:?} for {args:?}"),
        }
    }

    #[test]
    fn empty_args_mean_render_stdin() {
        let parsed = cli(&[]);
        assert!(parsed.command.is_none());
        assert_eq!(parsed.color, ColorWhen::Auto);
        assert!(!parsed.verbose);
    }

    #[test]
    fn global_options_before_and_after_subcommand() {
        let before = cli(&["--mode", "plain", "--color=never", "-v", "text"]);
        let after = cli(&["text", "--mode=plain", "--color", "never", "--verbose"]);
        assert_eq!(before.mode, Some(Mode::Plain));
        assert_eq!(after.mode, Some(Mode::Plain));
        assert_eq!(before.color, ColorWhen::Never);
        assert!(before.verbose && after.verbose);
        assert_eq!(before.command, Some(Command::Text { source: None }));
    }

    #[test]
    fn help_and_version_short_and_long() {
        assert_eq!(parse(["--help"]), ParseResult::Help(HelpTopic::Root));
        assert_eq!(parse(["-h"]), ParseResult::Help(HelpTopic::Root));
        assert_eq!(parse(["-vh"]), ParseResult::Help(HelpTopic::Root));
        assert_eq!(parse(["run", "--help"]), ParseResult::Help(HelpTopic::Run));
        assert_eq!(
            parse(["validate", "--help"]),
            ParseResult::Help(HelpTopic::Validate)
        );
        assert_eq!(parse(["text", "-h"]), ParseResult::Help(HelpTopic::Text));
        assert_eq!(parse(["--version"]), ParseResult::Version);
        assert_eq!(parse(["-V"]), ParseResult::Version);
    }

    #[test]
    fn run_requires_command_and_passes_through_after_double_dash() {
        assert!(err(&["run"]).contains("コマンド"));
        assert!(err(&["run", "--"]).contains("コマンド"));
        let parsed = cli(&[
            "run",
            "--record",
            "out.ndjson",
            "--",
            "echo",
            "--help",
            "-n",
        ]);
        match parsed.command {
            Some(Command::Run { record, command }) => {
                assert_eq!(record, Some(PathBuf::from("out.ndjson")));
                assert_eq!(command, vec!["echo", "--help", "-n"]);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn run_without_double_dash_starts_passthrough_at_command_name() {
        let parsed = cli(&["--mode", "plain", "run", "echo", "--help"]);
        match parsed.command {
            Some(Command::Run { command, .. }) => {
                assert_eq!(command, vec!["echo", "--help"]);
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(parsed.mode, Some(Mode::Plain));
    }

    #[test]
    fn validate_requires_exit_code_and_accepts_file_in_any_position() {
        assert!(err(&["validate"]).contains("--exit-code"));
        let parsed = cli(&[
            "validate",
            "out.ndjson",
            "--exit-code",
            "7",
            "--stderr",
            "err.txt",
            "--format",
            "text",
        ]);
        match parsed.command {
            Some(Command::Validate {
                file,
                exit_code,
                stderr,
                format,
            }) => {
                assert_eq!(file, Some(PathBuf::from("out.ndjson")));
                assert_eq!(exit_code, 7);
                assert_eq!(stderr, Some(PathBuf::from("err.txt")));
                assert_eq!(format, OutputFormat::Text);
            }
            other => panic!("{other:?}"),
        }
        let dashed = cli(&["validate", "--exit-code=-1", "-"]);
        match dashed.command {
            Some(Command::Validate {
                file, exit_code, ..
            }) => {
                assert_eq!(file, Some(PathBuf::from("-")));
                assert_eq!(exit_code, -1);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn rejects_unknown_flags_values_and_extra_args() {
        assert!(err(&["--unknown"]).contains("不明なオプション"));
        assert!(err(&["--mode"]).contains("値が必要"));
        assert!(err(&["--mode", "PLAIN"]).contains("不正"));
        assert!(err(&["--mode="]).contains("値が必要"));
        assert!(err(&["validate", "--exit-code", "abc"]).contains("不正"));
        assert!(err(&["text", "extra"]).contains("余分な引数"));
        assert!(err(&["help"]).contains("不明なコマンド"));
        assert!(err(&["--exit-code", "0"]).contains("--exit-code"));
        assert!(err(&["text", "--record", "x"]).contains("--record"));
    }

    #[test]
    fn warnings_and_progress_lines() {
        let parsed = cli(&["--warnings", "json", "--progress-lines"]);
        assert_eq!(parsed.warnings, WarningsFormat::Json);
        assert!(parsed.progress_lines);
    }
}
