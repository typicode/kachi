use serde::Serialize;

use crate::diag::Diag;

#[derive(Debug, Serialize)]
pub struct Token {
    pub name: String,
    pub value: String,
    // the properties the token is for, from the @for comment above it
    pub properties: Vec<String>,
    // in tokens.css, from 1
    pub line: usize,
}

pub fn parse_tokens(src: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    // the properties of the last @for comment: they hold until the next one
    let mut properties: Vec<String> = Vec::new();
    for (index, line) in src.lines().enumerate() {
        let line = line.trim();
        // a group starts with a comment on one line: /** @for padding, gap */
        if let Some(comment) = line.strip_prefix("/**") {
            let comment = comment.trim_end_matches("*/");
            if let Some(names) = comment.trim().strip_prefix("@for") {
                // a list, written as in CSS: commas, with or without spaces around them
                properties = names
                    .split(',')
                    .map(|name| name.trim().to_string())
                    // an empty @for, or two commas in a row, name no property
                    .filter(|name| !name.is_empty())
                    .collect();
            }
        }
        // a token is a custom property, one per line: --space-sm: 8px;
        if line.starts_with("--") {
            // a line without a colon is not a declaration: skipped for now
            if let Some((name, value)) = line.split_once(':') {
                tokens.push(Token {
                    name: name.trim().to_string(),
                    // without the semicolon that ends the declaration
                    value: value.trim().trim_end_matches(';').trim().to_string(),
                    properties: properties.clone(),
                    line: index + 1,
                });
            }
        }
    }
    tokens
}

pub fn check_tokens(tokens: &[Token]) -> Vec<Diag> {
    let mut diags = Vec::new();
    for token in tokens {
        // no @for above it: kachi cannot tell which properties the token is for
        if token.properties.is_empty() {
            diags.push(Diag {
                file: "tokens.css".to_string(),
                line: token.line,
                code: "token-without-for",
                message: format!("{}: no @for, so kachi cannot tell where it goes", token.name),
                fix: "add a comment above it listing the properties it is for: /** @for padding, margin, gap */".to_string(),
            });
        }
    }
    diags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_tokens() {
        let src = ":root {\n  --space-sm: 8px;\n  --color-fg: light-dark(#1b1f24, #e8eae6);\n}\n";
        let tokens = parse_tokens(src);
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].name, "--space-sm");
        assert_eq!(tokens[0].value, "8px");
        assert_eq!(tokens[1].name, "--color-fg");
        assert_eq!(tokens[1].value, "light-dark(#1b1f24, #e8eae6)");
        assert_eq!(tokens[0].line, 2);
        assert_eq!(tokens[1].line, 3);
    }

    #[test]
    fn reads_for_groups() {
        let src = ":root {\n  /** @for padding, gap */\n  --space-sm: 8px;\n  --space-lg: 24px;\n\n  /** @for border-radius */\n  --radius-sm: 4px;\n}\n";
        let tokens = parse_tokens(src);
        assert_eq!(tokens[0].properties, ["padding", "gap"]);
        assert_eq!(tokens[1].properties, ["padding", "gap"]);
        assert_eq!(tokens[2].properties, ["border-radius"]);
    }

    #[test]
    fn reports_a_token_without_for() {
        let src = ":root {\n  --space-sm: 8px;\n  /** @for gap */\n  --space-lg: 24px;\n}\n";
        let diags = check_tokens(&parse_tokens(src));
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "token-without-for");
        assert_eq!(diags[0].line, 2);
    }

    #[test]
    fn reports_a_token_under_an_empty_for() {
        let src = ":root {\n  /** @for */\n  --space-sm: 8px;\n}\n";
        let diags = check_tokens(&parse_tokens(src));
        assert_eq!(diags.len(), 1);
    }
}
