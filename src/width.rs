use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Display width in terminal columns. East Asian wide characters count as 2.
pub fn display_width(s: &str) -> usize {
    UnicodeWidthStr::width(s)
}

pub fn char_width(c: char) -> usize {
    UnicodeWidthChar::width(c).unwrap_or(0)
}

/// Truncate `s` so its display width is at most `max`, appending `ellipsis` when cut.
pub fn truncate_to_width(s: &str, max: usize, ellipsis: &str) -> String {
    if display_width(s) <= max {
        return s.to_string();
    }
    let ellipsis_w = display_width(ellipsis);
    if max <= ellipsis_w {
        return ellipsis.chars().take(max).collect();
    }
    let budget = max - ellipsis_w;
    let mut out = String::new();
    let mut used = 0;
    for c in s.chars() {
        let w = char_width(c);
        if used + w > budget {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push_str(ellipsis);
    out
}

/// Pad `s` on the right with spaces to `width` display columns.
pub fn pad_to_width(s: &str, width: usize) -> String {
    let w = display_width(s);
    if w >= width {
        s.to_string()
    } else {
        format!("{s}{}", " ".repeat(width - w))
    }
}

/// Wrap `text` to `width` display columns, breaking on character boundaries.
pub fn wrap_to_width(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![text.to_string()];
    }
    if text.is_empty() {
        return vec![String::new()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut used = 0;
    for c in text.chars() {
        if c == '\n' {
            lines.push(std::mem::take(&mut current));
            used = 0;
            continue;
        }
        let w = char_width(c);
        if used + w > width && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
            used = 0;
        }
        current.push(c);
        used += w;
    }
    lines.push(current);
    lines
}

/// True when `s` has no visible characters after stripping ANSI CSI sequences.
pub fn visible_is_empty(s: &str) -> bool {
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for d in chars.by_ref() {
                    if d.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        return false;
    }
    true
}

/// Strip ANSI CSI sequences so width calculations ignore styling.
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for d in chars.by_ref() {
                    if d.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn japanese_is_double_width() {
        assert_eq!(display_width("成功"), 4);
        assert_eq!(display_width("iOS"), 3);
        assert_eq!(display_width("バージョン"), 10);
        assert_eq!(display_width("ターゲット"), 10);
    }

    #[test]
    fn pad_uses_display_width() {
        let padded = pad_to_width("成功", 6);
        assert_eq!(display_width(&padded), 6);
        assert_eq!(padded, "成功  ");
    }

    #[test]
    fn truncate_respects_wide_chars() {
        let cut = truncate_to_width("ターゲット結果", 7, "…");
        assert!(display_width(&cut) <= 7);
        assert!(cut.ends_with('…'));
    }
}
