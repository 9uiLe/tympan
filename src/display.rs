use crate::render::{ColorWhen, Mode, WarningsFormat};
use crate::tty::{stdout_is_tty, terminal_width};

/// Fully resolved display decisions. After construction the renderer never
/// re-reads the environment or re-branches on CLI flags.
#[derive(Clone, Debug)]
pub struct DisplayProfile {
    pub mode: Mode,
    pub color: bool,
    pub decorations: bool,
    pub verbose: bool,
    pub width: usize,
    pub warnings_format: WarningsFormat,
    pub progress_lines: bool,
    /// Rich mode rewrites the live region with cursor motion.
    pub live: bool,
    pub unicode: bool,
    /// TTY and live output flush every visible update. Pipes use a block buffer.
    pub flush_each_line: bool,
}

impl DisplayProfile {
    pub fn detect(
        mode_override: Option<Mode>,
        color_when: ColorWhen,
        verbose: bool,
        warnings_format: WarningsFormat,
        progress_lines: bool,
        stdout_is_tty: bool,
    ) -> Self {
        let ci = env_nonempty("CI");
        let no_color = env_nonempty("NO_COLOR");
        let clicolor_force = env_nonempty("CLICOLOR_FORCE");
        let unicode_env = unicode_available();

        let mode = if let Some(m) = mode_override {
            m
        } else if ci || !stdout_is_tty {
            Mode::Plain
        } else if !unicode_env {
            Mode::Ascii
        } else {
            Mode::Rich
        };

        let want_color = match color_when {
            ColorWhen::Never => false,
            ColorWhen::Always => true,
            ColorWhen::Auto => {
                if no_color {
                    false
                } else if clicolor_force {
                    true
                } else {
                    stdout_is_tty && mode != Mode::Plain
                }
            }
        };
        let decorations = match color_when {
            ColorWhen::Always => true,
            ColorWhen::Never => false,
            ColorWhen::Auto => !no_color && want_color,
        };
        let color = want_color
            && color_when != ColorWhen::Never
            && !(no_color && color_when != ColorWhen::Always);
        let live = mode == Mode::Rich;

        Self {
            mode,
            color,
            decorations,
            verbose,
            width: terminal_width(),
            warnings_format,
            progress_lines,
            live,
            unicode: mode != Mode::Ascii,
            flush_each_line: stdout_is_tty || live,
        }
    }

    pub fn detect_stdio(
        mode_override: Option<Mode>,
        color_when: ColorWhen,
        verbose: bool,
        warnings_format: WarningsFormat,
        progress_lines: bool,
    ) -> Self {
        Self::detect(
            mode_override,
            color_when,
            verbose,
            warnings_format,
            progress_lines,
            stdout_is_tty(),
        )
    }
}

fn env_nonempty(name: &str) -> bool {
    std::env::var_os(name)
        .map(|v| !v.is_empty())
        .unwrap_or(false)
}

fn unicode_available() -> bool {
    if std::env::var("TERM").ok().as_deref() == Some("dumb") {
        return false;
    }
    let locale = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LC_CTYPE"))
        .or_else(|_| std::env::var("LANG"))
        .unwrap_or_default();
    locale.is_empty()
        || locale.to_ascii_uppercase().contains("UTF-8")
        || locale.to_ascii_uppercase().contains("UTF8")
}
