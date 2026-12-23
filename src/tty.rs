//! Terminal queries. The crate otherwise denies unsafe code; this is the
//! single ioctl needed to learn the live stdout width.

#![allow(unsafe_code)]

pub fn terminal_size() -> Option<(u16, u16)> {
    #[cfg(unix)]
    {
        unsafe {
            let mut ws: libc::winsize = std::mem::zeroed();
            if libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_col > 0 {
                return Some((ws.ws_col, ws.ws_row));
            }
        }
    }
    None
}

pub fn terminal_width() -> usize {
    if let Some((w, _)) = terminal_size() {
        if w > 0 {
            return w as usize;
        }
    }
    std::env::var("COLUMNS")
        .ok()
        .and_then(|s| s.parse().ok())
        .filter(|w| *w > 0)
        .unwrap_or(80)
}

pub fn stdout_is_tty() -> bool {
    std::io::IsTerminal::is_terminal(&std::io::stdout())
}
