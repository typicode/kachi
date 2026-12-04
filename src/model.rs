use serde::Serialize;

use crate::component::{Component, parse_component};
use crate::design::Design;
use crate::diag::Diag;
use crate::tokens::{Token, check_tokens, parse_tokens};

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
pub fn build_model(design: &Design, diags: &mut Vec<Diag>) -> Model {
    let tokens = parse_tokens(&design.tokens);
    // append takes the errors out of the list check_tokens made
    diags.append(&mut check_tokens(&tokens));
    let mut components = Vec::new();
    for file in &design.components {
        components.push(parse_component(&file.file, &file.source, diags));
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
    use crate::design::ComponentFile;
    use serde_json::json;

    #[test]
    fn writes_the_model_as_json() {
        let design = Design {
            tokens: ":root {\n  /** @for gap */\n  --space-sm: 8px;\n}\n".to_string(),
            components: vec![ComponentFile {
                file: "components/Card.css".to_string(),
                source: "/**\n * @variant tone? info|danger\n * @flag strong\n * @attr id string\n * @children header: CardHeader?\n * @parent Page\n */\n".to_string(),
            }],
        };
        let mut diags = Vec::new();
        let model = build_model(&design, &mut diags);
        assert_eq!(diags.len(), 0);
        assert_eq!(
            serde_json::to_value(&model).unwrap(),
            json!({
                "version": 1,
                "tokens": [
                    { "name": "--space-sm", "value": "8px", "properties": ["gap"], "line": 3 }
                ],
                "components": [{
                    "name": "Card",
                    "file": "components/Card.css",
                    "variants": [
                        { "name": "tone", "optional": true, "values": ["info", "danger"], "line": 2 }
                    ],
                    "flags": [{ "name": "strong", "line": 3 }],
                    "attrs": [{ "name": "id", "optional": false, "kind": "string", "line": 4 }],
                    "children": {
                        "kind": "parts",
                        "parts": [
                            { "field": "header", "component": "CardHeader", "count": "zeroOrOne", "line": 5 }
                        ]
                    },
                    "parents": ["Page"]
                }]
            })
        );
    }

    #[test]
    fn collects_the_errors_of_tokens_and_components() {
        let design = Design {
            tokens: ":root {\n  --space-sm: 8px;\n}\n".to_string(),
            components: vec![ComponentFile {
                file: "components/Badge.css".to_string(),
                source: "/**\n * @flag\n */\n".to_string(),
            }],
        };
        let mut diags = Vec::new();
        build_model(&design, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["token-without-for", "flag-syntax"]);
    }
}
