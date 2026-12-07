use serde::Serialize;

use crate::base::check_base;
use crate::component::{Component, parse_component};
use crate::diag::Diag;
use crate::slots::check_slots;
use crate::sources::Sources;
use crate::style::check_styles;
use crate::tokens::{Token, check_tokens, parse_tokens};
use crate::values::check_values;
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
    if let Some(base) = &sources.base {
        check_base(base, &tokens, diags);
    }
    let mut components = Vec::new();
    for file in &sources.components {
        let before = diags.len();
        let component = parse_component(&file.file, &file.source, diags);
        // the comment, the CSS and the tokens are compared when the file is read without error
        if diags.len() == before {
            check_styles(&component, diags);
            check_vars(&component, &tokens, diags);
            check_values(&component, &tokens, diags);
        }
        components.push(component);
    }
    // what links several components is checked once they are all read
    check_slots(&components, diags);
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
                "components/Card.css",
                "/**\n * A card.\n * @variant tone? info|danger\n * @flag strong\n * @attr id string\n * @slot header? CardHeader\n */\nsection[data-component=\"Card\"] {\n  &[data-tone=\"info\"], &[data-tone=\"danger\"], &[data-strong] { gap: 0; }\n}\n",
            ),
            ("components/CardHeader.css", "/**\n * @host Card\n * @content text\n */\nh2[data-component=\"CardHeader\"] {\n}\n"),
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
                        "name": "Card",
                        "file": "components/Card.css",
                        "element": "section",
                        "fixed": [],
                        "description": "A card.",
                        "variants": [
                            { "name": "tone", "attribute": "data-tone", "optional": true, "values": ["info", "danger"], "doc": "", "line": 3 }
                        ],
                        "flags": [{ "name": "strong", "attribute": "data-strong", "doc": "", "line": 4 }],
                        "attrs": [{ "name": "id", "optional": false, "type": "string", "doc": "", "line": 5 }],
                        "values": [],
                        "events": [],
                        "slots": [
                            { "name": "header", "optional": true, "component": "CardHeader", "multiple": false, "doc": "", "line": 6 }
                        ],
                        "content": "none",
                        "contentDoc": "",
                        "hosts": []
                    },
                    {
                        "name": "CardHeader",
                        "file": "components/CardHeader.css",
                        "element": "h2",
                        "fixed": [],
                        "description": "",
                        "variants": [],
                        "flags": [],
                        "attrs": [],
                        "values": [],
                        "events": [],
                        "slots": [],
                        "content": "text",
                        "contentDoc": "",
                        "hosts": ["Card"]
                    }
                ]
            })
        );
    }

    #[test]
    fn collects_the_errors_of_tokens_and_components() {
        let mut sources = sources(&[
            ("components/Badge.css", "/**\n * @flag\n */\nspan[data-component=\"Badge\"] {\n}\n"),
            ("components/Card.css", "/**\n * @slot header CardHeader\n */\nsection[data-component=\"Card\"] {\n}\n"),
        ]);
        sources.tokens = ":root {\n  --space-sm: 8px;\n}\n".to_string();
        let mut diags = Vec::new();
        build_model(&sources, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["token-without-for", "flag-syntax", "unknown-component"]);
    }

    #[test]
    fn checks_nothing_else_when_tokens_css_cannot_be_read() {
        let mut sources = sources(&[("components/Badge.css", "/**\n * @flag\n */\nspan[data-component=\"Badge\"] {\n  gap: var(--space-sm);\n}\n")]);
        sources.tokens = ":root {\n  /** @for gap */\n  --space-sm: 8px;\n".to_string();
        let mut diags = Vec::new();
        build_model(&sources, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["css-syntax"]);
    }
}
