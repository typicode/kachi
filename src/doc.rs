// a line of a /** … */ comment, without the * that starts it
pub struct DocLine {
    pub text: String,
    // in the file, from 1
    pub line: usize,
}

// the lines of a doc comment, from the text between /* and */ and the line it starts on;
// None for a plain /* … */
pub fn doc_lines(text: &str, first: usize) -> Option<Vec<DocLine>> {
    // /** … */: the text between /* and */ starts with the second *
    let body = text.strip_prefix('*')?;
    let mut lines = Vec::new();
    for (index, text) in body.lines().enumerate() {
        let text = text.trim().trim_start_matches('*').trim();
        // empty lines only space the comment out
        if !text.is_empty() {
            lines.push(DocLine {
                text: text.to_string(),
                line: first + index,
            });
        }
    }
    Some(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_doc_lines() {
        let lines = doc_lines("*\n * A short status label.\n *\n * @attr data-tone info|danger\n ", 1).unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!((lines[0].text.as_str(), lines[0].line), ("A short status label.", 2));
        assert_eq!((lines[1].text.as_str(), lines[1].line), ("@attr data-tone info|danger", 4));
    }

    #[test]
    fn reads_no_doc_line_in_a_plain_comment() {
        assert!(doc_lines(" a plain comment ", 1).is_none());
    }
}
