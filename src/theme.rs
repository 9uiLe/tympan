/// Fixed renderer theme. Symbols are chosen to be commonly single-width;
/// a trailing space after each symbol reduces ambiguous-width drift.
#[derive(Clone, Copy)]
pub struct Theme {
    pub unicode: bool,
}

impl Theme {
    pub fn info(self) -> &'static str {
        if self.unicode {
            "•"
        } else {
            "*"
        }
    }
    pub fn success(self) -> &'static str {
        if self.unicode {
            "✓"
        } else {
            "+"
        }
    }
    pub fn error(self) -> &'static str {
        if self.unicode {
            "✗"
        } else {
            "x"
        }
    }
    pub fn warn(self) -> &'static str {
        if self.unicode {
            "⚠"
        } else {
            "!"
        }
    }
    pub fn debug(self) -> &'static str {
        if self.unicode {
            "·"
        } else {
            "."
        }
    }
    pub fn skipped(self) -> &'static str {
        "-"
    }
    pub fn incomplete(self) -> &'static str {
        "!"
    }
    pub fn plain_start(self) -> &'static str {
        ">"
    }
    pub fn ellipsis(self) -> &'static str {
        if self.unicode {
            "…"
        } else {
            "..."
        }
    }
    pub fn header_rule(self) -> &'static str {
        if self.unicode {
            "─"
        } else {
            "-"
        }
    }
    pub fn spinner_frame(self, tick: usize) -> &'static str {
        if self.unicode {
            const FRAMES: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
            FRAMES[tick % FRAMES.len()]
        } else {
            const FRAMES: &[&str] = &["-", "\\", "|", "/"];
            FRAMES[tick % FRAMES.len()]
        }
    }
}

pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[2m";
pub const RED: &str = "\x1b[31m";
pub const GREEN: &str = "\x1b[32m";
pub const YELLOW: &str = "\x1b[33m";
pub const BLUE: &str = "\x1b[34m";
pub const CYAN: &str = "\x1b[36m";
