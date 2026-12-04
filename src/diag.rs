use std::fmt;

// an error in the design system: where it is, what is wrong, how to fix it
pub struct Diag {
    pub file: String,
    pub line: usize,
    // a short name for the kind of error: token-without-for
    pub code: &'static str,
    pub message: String,
    pub fix: String,
}

impl fmt::Display for Diag {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{}:{}  {} [{}]\n  fix: {}",
            self.file, self.line, self.message, self.code, self.fix
        )
    }
}
