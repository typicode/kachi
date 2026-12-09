use serde::Serialize;

use crate::base::check_base;
use crate::component::{Component, parse_component};
use crate::diag::Diag;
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

// the comment, the CSS and the tokens of a component are compared, then those of its parts
fn check_component(component: &Component, tokens: &[Token], diags: &mut Vec<Diag>) {
    check_styles(component, diags);
    check_vars(component, tokens, diags);
    check_values(component, tokens, diags);
    for slot in &component.slots {
        check_component(&slot.component, tokens, diags);
    }
}

// a component and its parts, however deep, each with the line that names it
fn list_components<'a>(component: &'a Component, line: usize, list: &mut Vec<(&'a Component, usize)>) {
    list.push((component, line));
    for slot in &component.slots {
        list_components(&slot.component, slot.place.line, list);
    }
}

// a name is one component's in the whole design system, a part's too
fn check_names(components: &[Component], diags: &mut Vec<Diag>) {
    let mut list = Vec::new();
    for component in components {
        // the component of a file is named by the file itself
        list_components(component, 1, &mut list);
    }
    for (index, (component, line)) in list.iter().enumerate() {
        // the same name earlier in the list
        if let Some((first, _)) = list[..index].iter().find(|(other, _)| other.name == component.name) {
            // a part did not choose its name: the error says where it comes from
            let named = if component.label == component.name {
                component.name.clone()
            } else {
                format!("{} is named {}", component.label, component.name)
            };
            let other = if first.label == first.name { "a component".to_string() } else { first.label.clone() };
            diags.push(Diag::new(
                &component.file,
                *line,
                "duplicate",
                &format!("{named}: already the name of {other}, in {}", first.file),
                "rename one of them: a name is one component's in the whole design system; a part is named after its host and its slot, CardHeader for header in Card",
            ));
        }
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
    if let Some(base) = &sources.base {
        check_base(base, &tokens, diags);
    }
    let mut components = Vec::new();
    for file in &sources.components {
        let before = diags.len();
        let component = parse_component(&file.file, &file.source, diags);
        // checked when the file is read without error
        if diags.len() == before {
            check_component(&component, &tokens, diags);
        }
        components.push(component);
    }
    // what links several components is checked once they are all read
    check_names(&components, diags);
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
                "/**\n * A card.\n * @variant tone? info|danger\n * @flag strong\n * @attr id string\n */\nsection[data-component=\"Card\"] {\n  &[data-tone=\"info\"], &[data-tone=\"danger\"], &[data-strong] { gap: 0; }\n\n  /**\n   * @slot optional\n   * @content text\n   */\n  & > h2[data-slot=\"header\"] {\n  }\n}\n",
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
                            {
                                "name": "header",
                                "optional": true,
                                "multiple": false,
                                // the line of its selector
                                "line": 14,
                                // the part, as any component: in the file of its host, named after both
                                "component": {
                                    "name": "CardHeader",
                                    "file": "components/Card.css",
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
            ("components/Badge.css", "/**\n * @flag\n */\nspan[data-component=\"Badge\"] {\n}\n"),
            // a part named as another component is: Card and badge make CardBadge
            ("components/Card.css", "section[data-component=\"Card\"] {\n  & > span[data-slot=\"badge\"] {\n  }\n}\n"),
            ("components/CardBadge.css", "span[data-component=\"CardBadge\"] {\n}\n"),
        ]);
        sources.tokens = ":root {\n  --space-sm: 8px;\n}\n".to_string();
        let mut diags = Vec::new();
        build_model(&sources, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["token-without-for", "tag-syntax", "duplicate"]);
        assert_eq!((diags[2].file.as_str(), diags[2].line), ("components/CardBadge.css", 1));
        // the part did not write that name: the error says which part it is
        assert_eq!(diags[2].message, "CardBadge: already the name of badge of Card, in components/Card.css");
    }

    #[test]
    fn checks_the_parts_of_a_component() {
        let codes = |part: &str| {
            let source = format!("section[data-component=\"Card\"] {{\n{part}\n}}\n");
            let mut diags = Vec::new();
            build_model(&sources(&[("components/Card.css", &source)]), &mut diags);
            diags.iter().map(|diag| (diag.code, diag.line)).collect::<Vec<_>>()
        };
        // a part, with its place and the given tags above it
        let part = |tags: &str, body: &str| {
            codes(&format!("  /**\n   * A title.\n{tags}   */\n  & > h2[data-slot=\"header\"] {{\n{body}  }}"))
        };
        assert_eq!(part("   * @flag strong\n", "    &[data-strong] { gap: var(--space-sm); }\n"), []);
        // a flag without a style, a token that does not exist, a token in a property it is not for
        assert_eq!(part("   * @flag strong\n", ""), [("unstyled", 4)]);
        assert_eq!(part("", "    gap: var(--space-md);\n"), [("unknown-token", 6)]);
        assert_eq!(part("", "    color: var(--space-sm);\n"), [("token-not-for", 6)]);
        // however deep
        let title = "    /** A title. */\n    & > span[data-slot=\"title\"] {\n      &[data-strong] { gap: 0; }\n    }\n";
        assert_eq!(part("", title), [("undeclared-style", 8)]);
    }

    #[test]
    fn names_a_part_by_its_slot_in_the_errors() {
        let source = "section[data-component=\"Card\"] {\n  & > h2[data-slot=\"header\"] {\n    &[data-big] { gap: 0; }\n  }\n}\n";
        let mut diags = Vec::new();
        build_model(&sources(&[("components/Card.css", source)]), &mut diags);
        // not CardHeader, a name the file does not write
        assert_eq!(diags[0].message, "[data-big]: no variant or flag big in the doc comment of header of Card");
    }

    #[test]
    fn checks_a_part_in_a_state_of_its_host() {
        // a Card with a flag, a part, and the look of the part in the given state
        let codes = |state: &str, declaration: &str| {
            let source = format!("/**\n * @flag compact\n */\nsection[data-component=\"Card\"] {{\n  /** A title. */\n  & > h2[data-slot=\"header\"] {{\n  }}\n  {state} > h2[data-slot=\"header\"] {{\n    {declaration}\n  }}\n}}\n");
            let mut diags = Vec::new();
            build_model(&sources(&[("components/Card.css", &source)]), &mut diags);
            diags.iter().map(|diag| (diag.code, diag.line)).collect::<Vec<_>>()
        };
        // the flag has its style, though only a part shows it
        assert_eq!(codes("&[data-compact]", "gap: var(--space-sm);"), []);
        // the state is checked as the host's, the declarations as the part's
        assert_eq!(codes("&[data-wide]", "gap: 0;"), [("undeclared-style", 8), ("unstyled", 2)]);
        assert_eq!(codes("&[data-compact]", "color: var(--space-sm);"), [("token-not-for", 9)]);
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
