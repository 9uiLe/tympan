use std::io::{BufRead, BufReader, BufWriter, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::render::{RenderOptions, Renderer};
use crate::tty::stdout_is_tty;

enum Incoming {
    Line { stream: &'static str, text: String },
}

const PIPE_BUF: usize = 64 * 1024;

pub fn run_wrapped(
    command: &[String],
    opts: RenderOptions,
    record: Option<&std::path::Path>,
) -> i32 {
    if command.is_empty() {
        eprintln!("tympan: 実行するコマンドがありません");
        eprintln!("使い方: tympan run -- <cmd> [args...]");
        return 2;
    }

    let mut child = match Command::new(&command[0])
        .args(&command[1..])
        .env("TYMPAN_PROGRESS", "1")
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(err) => {
            eprintln!("tympan: コマンドを起動できません: {err}");
            return if err.kind() == std::io::ErrorKind::NotFound {
                127
            } else {
                2
            };
        }
    };

    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");
    let (tx, rx) = mpsc::channel::<Incoming>();
    let tx_err = tx.clone();

    let keep_record = record.is_some();
    let stdout_handle = thread::spawn(move || read_child_lines(stdout, tx, "stdout", keep_record));
    let stderr_handle = thread::spawn(move || read_child_lines(stderr, tx_err, "stderr", false));

    let animate = opts.live && stdout_is_tty();
    // A wrapped child can run for a long time, so keep line-at-a-time delivery
    // even when stdout is a pipe. Bulk stdin rendering may block-buffer.
    let mut opts = opts;
    opts.flush_each_line = true;
    let recorded = drive_renderer(
        Renderer::new(
            BufWriter::with_capacity(PIPE_BUF, std::io::stdout()),
            std::io::stderr(),
            opts,
        ),
        rx,
        animate,
        stdout_handle,
        stderr_handle,
    );

    if let Some(path) = record {
        let mut body = recorded.join("\n");
        if !recorded.is_empty() {
            body.push('\n');
        }
        if let Err(err) = std::fs::write(path, body) {
            eprintln!("tympan: 記録ファイルを書けません: {err}");
        }
    }

    wait_exit_code(&mut child)
}

fn drive_renderer<W: Write, E: Write>(
    mut renderer: Renderer<W, E>,
    rx: mpsc::Receiver<Incoming>,
    animate: bool,
    stdout_handle: thread::JoinHandle<Vec<String>>,
    stderr_handle: thread::JoinHandle<Vec<String>>,
) -> Vec<String> {
    loop {
        match rx.recv_timeout(Duration::from_millis(80)) {
            Ok(Incoming::Line { stream, text }) => {
                let _ = renderer.handle_line(stream, &text);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if animate {
                    let _ = renderer.tick_spinner();
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    let recorded = stdout_handle.join().unwrap_or_default();
    let _ = stderr_handle.join();
    let _ = renderer.finish();
    recorded
}

fn read_child_lines<R: std::io::Read>(
    stream: R,
    tx: mpsc::Sender<Incoming>,
    name: &'static str,
    keep: bool,
) -> Vec<String> {
    let mut recorded = if keep { Some(Vec::new()) } else { None };
    let mut reader = BufReader::with_capacity(PIPE_BUF, stream);
    let mut buf = String::new();
    loop {
        buf.clear();
        match reader.read_line(&mut buf) {
            Ok(0) => break,
            Ok(_) => {
                strip_line_ending(&mut buf);
                if let Some(rec) = recorded.as_mut() {
                    rec.push(buf.clone());
                }
                if tx
                    .send(Incoming::Line {
                        stream: name,
                        text: buf.clone(),
                    })
                    .is_err()
                {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    recorded.unwrap_or_default()
}

pub fn render_stdin(opts: RenderOptions) -> i32 {
    render_stdin_to(Renderer::new(
        BufWriter::with_capacity(PIPE_BUF, std::io::stdout()),
        std::io::stderr(),
        opts,
    ))
}

fn render_stdin_to<W: Write, E: Write>(mut renderer: Renderer<W, E>) -> i32 {
    let stdin = std::io::stdin();
    let mut reader = BufReader::with_capacity(PIPE_BUF, stdin.lock());
    let mut buf = String::new();
    loop {
        buf.clear();
        match reader.read_line(&mut buf) {
            Ok(0) => break,
            Ok(_) => {
                strip_line_ending(&mut buf);
                let _ = renderer.handle_line("stdout", &buf);
            }
            Err(_) => break,
        }
    }
    let _ = renderer.finish();
    0
}

/// Match `BufRead::lines`: drop one trailing `\n` and at most one `\r`.
fn strip_line_ending(buf: &mut String) {
    if buf.ends_with('\n') {
        buf.pop();
        if buf.ends_with('\r') {
            buf.pop();
        }
    }
}

fn wait_exit_code(child: &mut std::process::Child) -> i32 {
    match child.wait() {
        Ok(status) => {
            if let Some(code) = status.code() {
                code
            } else {
                #[cfg(unix)]
                {
                    use std::os::unix::process::ExitStatusExt;
                    if let Some(sig) = status.signal() {
                        return 128 + sig;
                    }
                }
                1
            }
        }
        Err(err) => {
            eprintln!("tympan: 子プロセスの終了を待てません: {err}");
            1
        }
    }
}
