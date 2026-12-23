#![deny(unsafe_code)]

use std::io::IsTerminal;
use std::process::ExitCode;

use tympan::cli::{self, Command, OutputFormat, ParseResult, TextSource};
use tympan::display::DisplayProfile;
use tympan::run;
use tympan::textcmd;
use tympan::validate::{format_text, validate_paths, InputError};

fn main() -> ExitCode {
    let parsed = cli::parse(std::env::args().skip(1));
    let cli = match parsed {
        ParseResult::Cli(cli) => cli,
        ParseResult::Help(topic) => {
            print!("{}", cli::help_text(topic));
            return ExitCode::SUCCESS;
        }
        ParseResult::Version => {
            print!("{}", cli::version_text());
            return ExitCode::SUCCESS;
        }
        ParseResult::Error(msg) => {
            eprintln!("tympan: {msg}");
            eprintln!("使い方: tympan --help");
            return ExitCode::from(2);
        }
    };

    let opts = DisplayProfile::detect(
        cli.mode,
        cli.color,
        cli.verbose,
        cli.warnings,
        cli.progress_lines,
        std::io::stdout().is_terminal(),
    );

    let code = match cli.command {
        Some(Command::Run { record, command }) => {
            run::run_wrapped(&command, opts, record.as_deref())
        }
        Some(Command::Validate {
            file,
            exit_code,
            stderr,
            format,
        }) => run_validate(file, exit_code, stderr, format),
        Some(Command::Text { source }) => {
            let src = source.map(|s| match s {
                TextSource::Stdout => "stdout",
                TextSource::Stderr => "stderr",
            });
            textcmd::wrap_text_lines(src)
        }
        None => {
            if std::io::stdin().is_terminal() {
                eprintln!(
                    "tympan: パイプで NDJSON を渡すか、run / validate / text を使ってください"
                );
                eprintln!("使い方: tympan --help");
                2
            } else {
                run::render_stdin(opts)
            }
        }
    };

    ExitCode::from(code as u8)
}

fn run_validate(
    file: Option<std::path::PathBuf>,
    exit_code: i32,
    stderr: Option<std::path::PathBuf>,
    format: OutputFormat,
) -> i32 {
    let result = match validate_paths(file.as_deref(), stderr.as_deref(), exit_code) {
        Ok(result) => result,
        Err(InputError::Stdout(err)) => {
            eprintln!("tympan: 入力を読めません: {err}");
            return 2;
        }
        Err(InputError::Stderr(err)) => {
            eprintln!("tympan: stderr ファイルを読めません: {err}");
            return 2;
        }
    };
    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
        }
        OutputFormat::Text => {
            print!("{}", format_text(&result));
        }
    }
    if result.valid {
        0
    } else {
        1
    }
}
