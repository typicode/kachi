use serde::Serialize;

use crate::css::{Item, read_css};
use crate::diag::Diag;
use crate::doc::doc_lines;

#[derive(Debug, Serialize)]
pub struct Token {
    pub name: String,
    pub value: String,
    // the properties the token is for, from the @for comment above it
    pub properties: Vec<String>,
    // in tokens.css, from 1
    pub line: usize,
}

// the errors found while reading the CSS are added to diags
pub fn parse_tokens(src: &str, diags: &mut Vec<Diag>) -> Vec<Token> {
    let mut tokens = Vec::new();
    let items = match read_css("tokens.css", src) {
        Ok(items) => items,
        Err(diag) => {
            diags.push(diag);
            return tokens;
        }
    };
    for item in items {
        // the tokens are in the rules of tokens.css: :root { … }
        let Item::Block { items, .. } = item else {
            continue;
        };
        // the properties of the last @for comment: they hold until the next one, in the same rule
        let mut properties: Vec<String> = Vec::new();
        for item in items {
            match item {
                // a group starts with a doc comment: /** @for padding, gap */
                Item::Comment { text, line } => {
                    let Some(lines) = doc_lines(&text, line) else {
                        continue;
                    };
                    for doc in lines {
                        if let Some(names) = doc.text.strip_prefix("@for") {
                            // a list, written as in CSS: commas, with or without spaces around them
                            properties = names
                                .split(',')
                                .map(|name| name.trim().to_string())
                                // an empty @for, or two commas in a row, name no property
                                .filter(|name| !name.is_empty())
                                .collect();
                        }
                    }
                }
                // a token is a custom property: --space-sm: 8px;
                Item::Declaration {
                    property,
                    value,
                    line,
                } if property.starts_with("--") => tokens.push(Token {
                    name: property,
                    value,
                    properties: properties.clone(),
                    line,
                }),
                _ => {}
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

    // the tokens of a tokens.css that reads without error
    fn parse(src: &str) -> Vec<Token> {
        let mut diags = Vec::new();
        let tokens = parse_tokens(src, &mut diags);
        assert_eq!(diags.len(), 0);
        tokens
    }

    #[test]
    fn reads_tokens() {
        let src = ":root {\n  --space-sm: 8px;\n  --color-fg: light-dark(#1b1f24, #e8eae6);\n}\n";
        let tokens = parse(src);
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
        let tokens = parse(src);
        assert_eq!(tokens[0].properties, ["padding", "gap"]);
        assert_eq!(tokens[1].properties, ["padding", "gap"]);
        assert_eq!(tokens[2].properties, ["border-radius"]);
    }

    #[test]
    fn reports_a_token_without_for() {
        let src = ":root {\n  --space-sm: 8px;\n  /** @for gap */\n  --space-lg: 24px;\n}\n";
        let diags = check_tokens(&parse(src));
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "token-without-for");
        assert_eq!(diags[0].line, 2);
    }

    #[test]
    fn reports_a_token_under_an_empty_for() {
        let src = ":root {\n  /** @for */\n  --space-sm: 8px;\n}\n";
        let diags = check_tokens(&parse(src));
        assert_eq!(diags.len(), 1);
    }

    #[test]
    fn reads_what_the_lines_hid() {
        // several tokens on a line, a value on several lines, a ; inside a value
        let src = ":root { /** @for gap */ --a: 1px; --b: 2px;\n  /**\n   * @for font-family\n   */\n  --font:\n    \"Inter\",\n    sans-serif;\n  /** @for background */\n  --icon: url(data:image/svg+xml;utf8,x);\n}\n";
        let tokens = parse(src);
        let names: Vec<&str> = tokens.iter().map(|token| token.name.as_str()).collect();
        assert_eq!(names, ["--a", "--b", "--font", "--icon"]);
        assert_eq!(tokens[1].properties, ["gap"]);
        assert_eq!(tokens[2].value, "\"Inter\",\n    sans-serif");
        assert_eq!(tokens[2].properties, ["font-family"]);
        assert_eq!(tokens[2].line, 5);
        assert_eq!(tokens[3].value, "url(data:image/svg+xml;utf8,x)");
    }

    #[test]
    fn reports_css_that_cannot_be_read() {
        let mut diags = Vec::new();
        parse_tokens(":root {\n  /** @for gap */\n  --a: 1px;\n", &mut diags);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].file, "tokens.css");
        assert_eq!(diags[0].code, "css-syntax");
    }
}
