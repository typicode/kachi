// an error in the design system: where it is, what is wrong, how to fix it
pub struct Diag {
    pub file: String,
    pub line: usize,
    // a short name for the kind of error: token-without-for
    pub code: &'static str,
    pub message: String,
    pub fix: String,
}

impl Diag {
    pub fn new(file: &str, line: usize, code: &'static str, message: &str, fix: &str) -> Diag {
        Diag {
            file: file.to_string(),
            line,
            code,
            message: message.to_string(),
            fix: fix.to_string(),
        }
    }
}

// the codes a terminal reads as a style, and the one that ends it
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[1;31m";
const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

// text in a style when color is on, the text alone when it is off
fn paint(color: bool, style: &str, text: &str) -> String {
    if color {
        format!("{style}{text}{RESET}")
    } else {
        text.to_string()
    }
}

impl Diag {
    // the error as printed: where it is, what is wrong, how to fix it, one line each
    pub fn render(&self, color: bool) -> String {
        let place = format!("{}:{}", self.file, self.line);
        let code = format!("[{}]", self.code);
        format!(
            "{}\n  {}  {}  {}\n  {}    {}",
            paint(color, BOLD, &place),
            paint(color, RED, "error"),
            self.message,
            paint(color, DIM, &code),
            paint(color, GREEN, "fix"),
            self.fix
        )
    }
}

// the last line: how many errors were found
pub fn summary(count: usize, color: bool) -> String {
    let noun = if count == 1 { "error" } else { "errors" };
    paint(color, RED, &format!("{count} {noun}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_is_three_lines() {
        let diag = Diag::new("components/badge.css", 3, "unstyled", "no style for info", "add one");
        assert_eq!(
            diag.render(false),
            "components/badge.css:3\n  error  no style for info  [unstyled]\n  fix    add one"
        );
    }

    #[test]
    fn color_wraps_the_labels() {
        let diag = Diag::new("a.css", 1, "unstyled", "message", "fix it");
        assert!(diag.render(true).starts_with("\x1b[1ma.css:1\x1b[0m\n"));
    }

    #[test]
    fn the_summary_counts_errors() {
        assert_eq!(summary(1, false), "1 error");
        assert_eq!(summary(2, false), "2 errors");
    }
}
