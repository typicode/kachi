// base.css: what belongs to no component, the page itself. A short list of forms.

use crate::component::Read;
use crate::css::{Item, read_css, read_vars};
use crate::diag::Diag;
use crate::tokens::Token;
use crate::reads::check_read;

const FILE: &str = "base.css";

// what a rule of base.css can be about: the page. Not *, which would reach into every component
const SELECTORS: [&str; 2] = ["html", "body"];

// something in base.css that is not a form kachi reads
fn syntax_error(line: usize, problem: &str, fix: &str) -> Diag {
    Diag::new(FILE, line, "file-syntax", problem, fix)
}

// the errors are added to diags
pub fn check_base(src: &str, tokens: &[Token], diags: &mut Vec<Diag>) {
    let items = match read_css(FILE, src) {
        Ok(items) => items,
        Err(diag) => {
            diags.push(diag);
            return;
        }
    };
    for item in items {
        let (prelude, line, items) = match item {
            Item::Comment { .. } => continue,
            Item::Declaration { property, line, .. } => {
                diags.push(syntax_error(line, &format!("{property}: a declaration outside a rule"), "move it inside a rule: body { … }"));
                continue;
            }
            Item::Block { prelude, line, items } => (prelude, line, items),
        };
        // html, body: each selector of the list is one of the few base.css knows
        if let Some(wrong) = prelude.split(',').map(|selector| selector.trim()).find(|selector| !SELECTORS.contains(selector)) {
            diags.push(syntax_error(
                line,
                &format!("{wrong}: not a selector of base.css"),
                &format!("base.css styles the page, not what is in it: {}; anything else is a component", SELECTORS.join(", ")),
            ));
            continue;
        }
        for item in items {
            match item {
                Item::Comment { .. } => {}
                Item::Declaration { property, line, .. } if property.starts_with("--") => diags.push(syntax_error(
                    line,
                    &format!("{property}: a custom property declared in base.css"),
                    "a value shared by the design system is a token, in tokens.css",
                )),
                // a var() is checked as in a component: a token, for this property
                Item::Declaration { property, value, line } => match read_vars(&value) {
                    Some(names) => {
                        for name in names {
                            let read = Read { property: property.clone(), name, line };
                            check_read(FILE, &read, tokens, diags);
                        }
                    }
                    None => diags.push(Diag::new(
                        FILE,
                        line,
                        "var-syntax",
                        &format!("{property}: {value}: a var() that is not one name"),
                        "write var(--space-sm), with no fallback value: a token always has a value",
                    )),
                },
                Item::Block { prelude, line, .. } => diags.push(syntax_error(
                    line,
                    &format!("{prelude}: a rule inside a rule"),
                    "base.css holds rules with declarations, nothing nested",
                )),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::parse_tokens;

    // the errors of this base.css, with a token for gap and one for color
    fn check(src: &str) -> Vec<Diag> {
        let mut diags = Vec::new();
        let tokens = parse_tokens(":root {\n  /** @for gap */\n  --space-sm: 8px;\n  /** @for color, background */\n  --color-fg: black;\n}\n", &mut diags);
        check_base(src, &tokens, &mut diags);
        diags
    }

    #[test]
    fn accepts_the_page() {
        let src = "/* the base */\nhtml {\n  gap: 0;\n}\n\nhtml, body {\n  margin: 0;\n  color: var(--color-fg);\n}\n";
        assert_eq!(check(src).len(), 0);
    }

    #[test]
    fn refuses_what_is_not_a_form_of_base_css() {
        let src = "a { gap: 0; }\nbody, [data-component=\"card\"] { gap: 0; }\nbody {\n  --x: 1px;\n  & p { gap: 0; }\n}\n@media print { body { gap: 0; } }\n*, *::before { gap: 0; }\n";
        let diags = check(src);
        let lines: Vec<usize> = diags.iter().map(|diag| diag.line).collect();
        assert_eq!(lines, [1, 2, 4, 5, 7, 8]);
        assert!(diags.iter().all(|diag| diag.code == "file-syntax" && diag.file == "base.css"));
        assert_eq!(diags[0].message, "a: not a selector of base.css");
        assert_eq!(diags[1].message, "[data-component=\"card\"]: not a selector of base.css");
    }

    #[test]
    fn checks_a_var_against_the_tokens() {
        let src = "body {\n  color: var(--space-sm);\n  gap: var(--space-xs);\n  background: var(--color-fg, red);\n}\n";
        let codes: Vec<&str> = check(src).iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["token-not-for", "unknown-token", "var-syntax"]);
    }

    #[test]
    fn reports_css_that_cannot_be_read() {
        let diags = check("body {\n  margin: 0;\n");
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "css-syntax");
        assert_eq!(diags[0].file, "base.css");
    }
}
