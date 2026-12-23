/// NDJSON / text line splitting with the original validator rules:
/// a trailing newline does not produce an extra empty line, and every
/// trailing `\r` on a line is stripped (`trim_end_matches`).
pub struct Lines<'a> {
    rest: Option<&'a str>,
}

impl<'a> Lines<'a> {
    pub fn new(text: &'a str) -> Self {
        if text.is_empty() {
            Self { rest: None }
        } else {
            Self { rest: Some(text) }
        }
    }
}

impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        let rest = self.rest?;
        if let Some(idx) = rest.find('\n') {
            let line = rest[..idx].trim_end_matches('\r');
            let after = &rest[idx + 1..];
            self.rest = if after.is_empty() { None } else { Some(after) };
            Some(line)
        } else {
            self.rest = None;
            Some(rest.trim_end_matches('\r'))
        }
    }
}

pub fn count_lines(text: &str) -> usize {
    Lines::new(text).count()
}

/// Normalize one `BufRead::read_line` buffer to the same line text as [`Lines`].
/// Returns `false` on EOF.
pub fn normalize_read_line(buf: &mut String) -> bool {
    if buf.is_empty() {
        return false;
    }
    if buf.ends_with('\n') {
        buf.pop();
    }
    let trimmed = buf.trim_end_matches('\r').len();
    buf.truncate(trimmed);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collect(text: &str) -> Vec<&str> {
        Lines::new(text).collect()
    }

    #[test]
    fn empty_input_has_no_lines() {
        assert!(collect("").is_empty());
        assert_eq!(count_lines(""), 0);
    }

    #[test]
    fn trailing_newline_does_not_add_empty_line() {
        assert_eq!(collect("a\nb\n"), vec!["a", "b"]);
        assert_eq!(collect("a\nb"), vec!["a", "b"]);
    }

    #[test]
    fn lone_newline_is_one_empty_line() {
        assert_eq!(collect("\n"), vec![""]);
    }

    #[test]
    fn strips_all_trailing_cr() {
        assert_eq!(collect("a\r\nb\r\n"), vec!["a", "b"]);
        assert_eq!(collect("a\r\r\n"), vec!["a"]);
        assert_eq!(collect("a\r"), vec!["a"]);
    }

    #[test]
    fn keeps_interior_blank_lines() {
        assert_eq!(collect("a\n\nb\n"), vec!["a", "", "b"]);
    }

    #[test]
    fn normalize_matches_iterator() {
        let mut buf = String::from("hello\r\r\n");
        assert!(normalize_read_line(&mut buf));
        assert_eq!(buf, "hello");
        buf.clear();
        assert!(!normalize_read_line(&mut buf));
    }
}
