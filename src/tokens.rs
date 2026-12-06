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

// what tokens.css holds, said in every error about its form
const FORM: &str = "tokens.css holds :root { … } with the tokens and color-scheme, and :root[data-theme=\"dark\"] { color-scheme: dark; } for a theme a page forces";

// something in tokens.css that is not a form kachi reads
fn syntax_error(line: usize, problem: &str) -> Diag {
    Diag::new("tokens.css", line, "tokens-syntax", problem, FORM)
}

// :root[data-theme="dark"]: the rule of a theme a page forces
fn is_theme(prelude: &str) -> bool {
    let Some(value) = prelude.strip_prefix(":root[data-theme=").and_then(|rest| rest.strip_suffix("]")) else {
        return false;
    };
    // the name in quotes, single or double: letters, digits and hyphens
    let name = value
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .or_else(|| value.strip_prefix('\'').and_then(|rest| rest.strip_suffix('\'')));
    match name {
        Some(name) => !name.is_empty() && name.chars().all(|letter| letter.is_ascii_alphanumeric() || letter == '-'),
        None => false,
    }
}

// the properties a doc comment lists: /** @for padding, gap */
// None for a comment that has no @for
fn read_for(text: &str, line: usize) -> Option<Vec<String>> {
    // the last @for of the comment is the one that holds
    let names = doc_lines(text, line)?
        .iter()
        .rev()
        .find_map(|doc| doc.text.strip_prefix("@for").map(|names| names.to_string()))?;
    // a list, written as in CSS: commas, with or without spaces around them
    let properties = names
        .split(',')
        .map(|name| name.trim().to_string())
        // an empty @for, or two commas in a row, name no property
        .filter(|name| !name.is_empty())
        .collect();
    Some(properties)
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
        let (prelude, line, items) = match item {
            Item::Comment { .. } => continue,
            Item::Declaration { property, line, .. } => {
                diags.push(syntax_error(line, &format!("{property}: a declaration outside a rule")));
                continue;
            }
            Item::Block { prelude, line, items } => (prelude, line, items),
        };
        // the tokens are in :root; a theme's rule only says which color scheme it is
        let root = prelude == ":root";
        if !root && !is_theme(&prelude) {
            diags.push(syntax_error(line, &format!("{prelude}: not a rule of tokens.css")));
            continue;
        }
        // the properties of the last @for comment: they hold until the next one, in the same rule
        let mut properties: Vec<String> = Vec::new();
        for item in items {
            match item {
                // a group starts with a doc comment: /** @for padding, gap */
                Item::Comment { text, line } => {
                    if let Some(found) = read_for(&text, line) {
                        properties = found;
                    }
                }
                // a token is a custom property: --space-sm: 8px;
                Item::Declaration {
                    property,
                    value,
                    line,
                } if property.starts_with("--") => {
                    if root {
                        tokens.push(Token {
                            name: property,
                            value,
                            properties: properties.clone(),
                            line,
                        });
                    } else {
                        // one value per token: light-dark() gives a color for each scheme
                        diags.push(syntax_error(line, &format!("{property}: a token in a theme's rule")));
                    }
                }
                // what makes light-dark() choose: the page's scheme, or the one a theme forces
                Item::Declaration { property, .. } if property == "color-scheme" => {}
                Item::Declaration { property, line, .. } => {
                    diags.push(syntax_error(line, &format!("{property}: not a token, and not color-scheme")));
                }
                Item::Block { prelude, line, .. } => {
                    diags.push(syntax_error(line, &format!("{prelude}: a rule inside a rule")));
                }
            }
        }
    }
    tokens
}

pub fn check_tokens(tokens: &[Token]) -> Vec<Diag> {
    let mut diags = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        // the same name above: a browser keeps the last value, and kachi would read the first @for
        if let Some(first) = tokens[..index].iter().find(|other| other.name == token.name) {
            diags.push(Diag::new(
                "tokens.css",
                token.line,
                "duplicate-name",
                &format!("{}: already declared line {}", token.name, first.line),
                "keep one of them: a browser only keeps the last",
            ));
        }
        // no @for above it: kachi cannot tell which properties the token is for
        if token.properties.is_empty() {
            diags.push(Diag::new(
                "tokens.css",
                token.line,
                "token-without-for",
                &format!("{}: no @for, so kachi cannot tell where it goes", token.name),
                "add a comment above it listing the properties it is for: /** @for padding, margin, gap */",
            ));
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
    fn reports_a_token_declared_twice() {
        let src = ":root {\n  /** @for gap */\n  --a: 1px;\n  --b: 2px;\n  /** @for padding */\n  --a: 3px;\n}\n";
        let diags = check_tokens(&parse(src));
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "duplicate-name");
        assert_eq!(diags[0].line, 6);
        assert_eq!(diags[0].message, "--a: already declared line 3");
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
    fn reads_the_theme() {
        let src = ":root {\n  color-scheme: light dark;\n  /** @for gap */\n  --a: 1px;\n}\n\n:root[data-theme=\"dark\"] {\n  color-scheme: dark;\n}\n:root[data-theme='high-contrast'] { color-scheme: dark; }\n";
        assert_eq!(parse(src).len(), 1);
    }

    #[test]
    fn refuses_what_is_not_a_form_of_tokens_css() {
        let src = "body {\n  margin: 0;\n}\n:root {\n  margin: 0;\n  & a { gap: 0; }\n}\n:root[data-theme=\"dark\"] {\n  --a: 1px;\n}\n:root[data-theme=dark] {}\n@media print { :root { --b: 1px; } }\n";
        let mut diags = Vec::new();
        let tokens = parse_tokens(src, &mut diags);
        assert_eq!(tokens.len(), 0);
        let lines: Vec<usize> = diags.iter().map(|diag| diag.line).collect();
        assert_eq!(lines, [1, 5, 6, 9, 11, 12]);
        assert!(diags.iter().all(|diag| diag.code == "tokens-syntax"));
        assert_eq!(diags[0].message, "body: not a rule of tokens.css");
        assert_eq!(diags[1].message, "margin: not a token, and not color-scheme");
        assert_eq!(diags[2].message, "& a: a rule inside a rule");
        assert_eq!(diags[3].message, "--a: a token in a theme's rule");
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
