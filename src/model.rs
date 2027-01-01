use serde::Serialize;

use crate::base::check_base;
use crate::component::{Component, parse_component};
use crate::diag::Diag;
use crate::globals::check_globals;
use crate::sources::Sources;
use crate::style::check_styles;
use crate::tokens::{Token, check_tokens, parse_tokens};
use crate::reads::check_reads;
use crate::vars::check_vars;

// what kachi understood of the design system: written as JSON by kachi json
#[derive(Serialize)]
pub struct Model {
    // the version of the JSON format: goes up when a reader would break
    pub version: u32,
    pub tokens: Vec<Token>,
    // sorted by file name
    pub components: Vec<Component>,
}

// the comment, the CSS and the tokens of a component are compared, then those of its parts
fn check_component(component: &Component, tokens: &[Token], diags: &mut Vec<Diag>) {
    check_styles(component, diags);
    check_reads(component, tokens, diags);
    check_vars(component, tokens, diags);
    for slot in &component.slots {
        check_component(&slot.component, tokens, diags);
    }
}

// the errors found on the way are added to diags
pub fn build_model(sources: &Sources, diags: &mut Vec<Diag>) -> Model {
    let before = diags.len();
    let tokens = parse_tokens(&sources.tokens, diags);
    // tokens.css cannot be read: nothing can be checked without the tokens, so nothing else is
    if diags[before..].iter().any(|diag| diag.code == "css-syntax") {
        return Model {
            version: 1,
            tokens,
            components: Vec::new(),
        };
    }
    // append takes the errors out of the list check_tokens made
    diags.append(&mut check_tokens(&tokens));
    // the errors of a file are given in the order of its lines, whatever check found them
    diags[before..].sort_by_key(|diag| diag.line);
    if let Some(base) = &sources.base {
        let before = diags.len();
        check_base(base, &tokens, diags);
        diags[before..].sort_by_key(|diag| diag.line);
    }
    let mut components = Vec::new();
    for file in &sources.components {
        let before = diags.len();
        let component = parse_component(&file.file, &file.source, diags);
        // checked when the file is read without error
        if diags.len() == before {
            check_component(&component, &tokens, diags);
        }
        // compared with the files before it: what is beside a rule is global to the page
        check_globals(&component, &components, &tokens, diags);
        diags[before..].sort_by_key(|diag| diag.line);
        components.push(component);
    }
    Model {
        version: 1,
        tokens,
        components,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::ComponentFile;
    use serde_json::json;

    // a design system with one token and the given components, as (file, source)
    fn sources(components: &[(&str, &str)]) -> Sources {
        Sources {
            tokens: ":root {\n  /** @for gap */\n  --space-sm: 8px;\n}\n".to_string(),
            base: None,
            components: components
                .iter()
                .map(|(file, source)| ComponentFile {
                    file: file.to_string(),
                    source: source.to_string(),
                })
                .collect(),
        }
    }

    #[test]
    fn writes_the_model_as_json() {
        let sources = sources(&[
            (
                "components/card.css",
                "/**\n * A card.\n * @attr data-tone? info|danger\n * @attr data-strong boolean\n * @attr id string\n */\nsection[data-component=\"card\"] {\n  &[data-tone=\"info\"], &[data-tone=\"danger\"], &[data-strong] { gap: 0; }\n\n  /**\n   * @slot optional\n   * @content text\n   */\n  & > h2[data-slot=\"header\"] {\n  }\n}\n",
            ),
        ]);
        let mut diags = Vec::new();
        let model = build_model(&sources, &mut diags);
        assert_eq!(diags.len(), 0);
        assert_eq!(
            serde_json::to_value(&model).unwrap(),
            json!({
                "version": 1,
                "tokens": [
                    { "name": "--space-sm", "value": "8px", "properties": ["gap"], "line": 3 }
                ],
                "components": [
                    {
                        "name": "card",
                        "file": "components/card.css",
                        "element": "section",
                        "fixed": [],
                        "description": "A card.",
                        "attrs": [
                            { "name": "data-tone", "optional": true, "type": "info|danger", "doc": "", "line": 3 },
                            // there or not: a boolean can always be left out
                            { "name": "data-strong", "optional": true, "type": "boolean", "doc": "", "line": 4 },
                            { "name": "id", "optional": false, "type": "string", "doc": "", "line": 5 }
                        ],
                        "vars": [],
                        "slots": [
                            {
                                "name": "header",
                                "arity": "optional",
                                // the line of its selector
                                "line": 14,
                                // the part, as any component, in the file of its host; it has no name
                                "component": {
                                    "file": "components/card.css",
                                    "element": "h2",
                                    "fixed": [],
                                    "description": "",
                                    "attrs": [],
                                    "vars": [],
                                    "slots": [],
                                    "content": "text",
                                    "contentDoc": ""
                                }
                            }
                        ],
                        "content": "none",
                        "contentDoc": ""
                    }
                ]
            })
        );
    }

    #[test]
    fn collects_the_errors_of_tokens_and_components() {
        let mut sources = sources(&[
            ("components/badge.css", "/**\n * @attr\n */\nspan[data-component=\"badge\"] {\n}\n"),
            // a part has no name: badge of card and the component card-badge are two things
            ("components/card.css", "section[data-component=\"card\"] {\n  /** @slot one */\n  & > span[data-slot=\"badge\"] {\n  }\n}\n"),
            ("components/card-badge.css", "span[data-component=\"card-badge\"] {\n}\n"),
        ]);
        sources.tokens = ":root {\n  --space-sm: 8px;\n}\n".to_string();
        let mut diags = Vec::new();
        build_model(&sources, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["token-without-for", "tag-syntax"]);
    }

    #[test]
    fn gives_the_errors_of_a_file_in_the_order_of_its_lines() {
        // found in another order: the style of a value not declared (line 8) before the tokens (6 and 7)
        let source = "/**\n * @attr data-tone info|danger\n * @content text\n */\nspan[data-component=\"badge\"] {\n  &[data-tone=\"info\"] { gap: var(--space-xl); }\n  &[data-tone=\"danger\"] { color: var(--space-sm); }\n  &[data-tone=\"success\"] { gap: 0; }\n}\n";
        let mut diags = Vec::new();
        build_model(&sources(&[("components/badge.css", source)]), &mut diags);
        let found: Vec<(&str, usize)> = diags.iter().map(|diag| (diag.code, diag.line)).collect();
        assert_eq!(found, [("unknown-token", 6), ("token-not-for", 7), ("unknown-value", 8)]);
    }

    #[test]
    fn checks_the_parts_of_a_component() {
        let codes = |part: &str| {
            let source = format!("section[data-component=\"card\"] {{\n{part}\n}}\n");
            let mut diags = Vec::new();
            build_model(&sources(&[("components/card.css", &source)]), &mut diags);
            diags.iter().map(|diag| (diag.code, diag.line)).collect::<Vec<_>>()
        };
        // a part, with its place and the given tags above it
        let part = |tags: &str, body: &str| {
            codes(&format!("  /**\n   * @slot one\n{tags}   */\n  & > h2[data-slot=\"header\"] {{\n{body}  }}"))
        };
        assert_eq!(part("   * @attr data-strong boolean\n", "    &[data-strong] { gap: var(--space-sm); }\n"), []);
        // a data-* attribute without a style, a token that does not exist, a token in a property it is not for
        assert_eq!(part("   * @attr data-strong boolean\n", ""), [("unstyled", 4)]);
        assert_eq!(part("", "    gap: var(--space-md);\n"), [("unknown-token", 6)]);
        assert_eq!(part("", "    color: var(--space-sm);\n"), [("token-not-for", 6)]);
        // however deep
        let title = "    /** @slot one */\n    & > span[data-slot=\"title\"] {\n      &[data-strong] { gap: 0; }\n    }\n";
        assert_eq!(part("", title), [("undeclared-style", 8)]);
    }

    #[test]
    fn names_a_part_by_its_slot_in_the_errors() {
        let source = "section[data-component=\"card\"] {\n  /** @slot one */ & > h2[data-slot=\"header\"] {\n    &[data-big] { gap: 0; }\n  }\n}\n";
        let mut diags = Vec::new();
        build_model(&sources(&[("components/card.css", source)]), &mut diags);
        // not card-header, a name the file does not write
        assert_eq!(diags[0].message, "[data-big]: no attribute data-big in the doc comment of header of card");
    }

    #[test]
    fn checks_a_part_in_a_state_of_its_host() {
        // a card with a data-* attribute, a part, and the look of the part in the given state
        let codes = |state: &str, declaration: &str| {
            let source = format!("/**\n * @attr data-compact boolean\n */\nsection[data-component=\"card\"] {{\n  /** @slot one */\n  & > h2[data-slot=\"header\"] {{\n  }}\n  {state} > h2[data-slot=\"header\"] {{\n    {declaration}\n  }}\n}}\n");
            let mut diags = Vec::new();
            build_model(&sources(&[("components/card.css", &source)]), &mut diags);
            diags.iter().map(|diag| (diag.code, diag.line)).collect::<Vec<_>>()
        };
        // the attribute has its style, though only a part shows it
        assert_eq!(codes("&[data-compact]", "gap: var(--space-sm);"), []);
        // the state is checked as the host's, the declarations as the part's
        assert_eq!(codes("&[data-wide]", "gap: 0;"), [("unstyled", 2), ("undeclared-style", 8)]);
        assert_eq!(codes("&[data-compact]", "color: var(--space-sm);"), [("token-not-for", 9)]);
    }

    #[test]
    fn checks_nothing_else_when_tokens_css_cannot_be_read() {
        let mut sources = sources(&[("components/badge.css", "/**\n * @attr\n */\nspan[data-component=\"badge\"] {\n  gap: var(--space-sm);\n}\n")]);
        sources.tokens = ":root {\n  /** @for gap */\n  --space-sm: 8px;\n".to_string();
        let mut diags = Vec::new();
        build_model(&sources, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["css-syntax"]);
    }
}
