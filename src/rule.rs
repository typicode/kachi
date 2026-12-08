// The CSS of a component, after its doc comment: one rule, for its own element.
//
//   input[type="checkbox"][data-component="Checkbox"] {   the element, fixed attributes, the name
//     padding: var(--space-sm);                            a token
//     &[data-tone="info"] { … }                            a rule nested in it, about the same element
//   }

use crate::component::{Component, Fixed, STYLE_FIX, STYLE_KEPT, Var, is_component_name};
use crate::css::{Item, read_selector, read_styled, read_vars};
use crate::diag::Diag;

// the at-rules that go beside a component's rule: what they declare is global to the page
const GLOBAL_AT_RULES: [&str; 3] = ["@keyframes", "@property", "@font-face"];

// the selector of the component's rule: its element, its fixed attributes, then its name
// input[type="checkbox"][data-component="Checkbox"]
fn read_root(file: &str, prelude: &str, line: usize, component: &mut Component) -> Result<(), Diag> {
    let syntax_error = |problem: &str| {
        Diag::new(
            file,
            line,
            "selector-syntax",
            &format!("{prelude}: {problem}"),
            "write the element, then the component: span[data-component=\"Badge\"]; an attribute every instance has goes between them: input[type=\"checkbox\"][data-component=\"Checkbox\"]",
        )
    };
    let Some(mut selector) = read_selector(prelude) else {
        return Err(syntax_error("not an element and its component"));
    };
    let lowercase = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-';
    if !selector.element.chars().all(lowercase) {
        return Err(syntax_error("the element is not in lowercase"));
    }
    // the last attribute names the component
    let name = match selector.attributes.pop() {
        Some((attribute, name)) if attribute == "data-component" => name,
        _ => return Err(syntax_error("data-component is not the last attribute")),
    };
    // the ones before it are fixed, each written once
    let mut fixed: Vec<Fixed> = Vec::new();
    for (name, value) in selector.attributes {
        if name == "data-component" || fixed.iter().any(|other| other.name == name) {
            return Err(syntax_error(&format!("{name} is written twice")));
        }
        if name == "style" {
            return Err(Diag::new(file, line, "selector-syntax", &format!("{prelude}: {STYLE_KEPT}"), STYLE_FIX));
        }
        // data-* is where variants and flags go: the view chooses them, the selector fixes none
        if name.starts_with("data-") {
            return Err(Diag::new(
                file,
                line,
                "selector-syntax",
                &format!("{prelude}: {name} is fixed, and a data-* attribute is a variant or a flag"),
                "remove it from the selector: what every instance has is styled in the rule itself, what the view chooses is a @variant or a @flag",
            ));
        }
        fixed.push(Fixed { name, value });
    }
    if !is_component_name(&name) {
        return Err(Diag::new(
            file,
            line,
            "invalid-name",
            &format!("{prelude}: \"{name}\" is not a component's name"),
            "a component's name starts with a capital letter, then letters and digits: CardHeader",
        ));
    }
    // the file is named after its component: components/Badge.css
    if name != component.name {
        return Err(Diag::new(
            file,
            line,
            "wrong-name",
            &format!("{prelude}: the rule is for {name}, in the file of {}", component.name),
            &format!("give both the same name: rename the file {name}.css, or write [data-component=\"{}\"]", component.name),
        ));
    }
    component.element = selector.element;
    component.fixed = fixed;
    Ok(())
}

// What a block holds: its declarations, and the blocks in it.
// nested: the blocks are rules nested in the component's rule, so their selectors are read;
// not so in @keyframes, beside the rule.
fn read_block(file: &str, items: &[Item], nested: bool, component: &mut Component, diags: &mut Vec<Diag>) {
    for item in items {
        match item {
            Item::Comment { .. } => {}
            // --gap: 8px; a custom property of the component's own
            Item::Declaration { property, line, .. } if property.starts_with("--") => diags.push(Diag::new(
                file,
                *line,
                "local-property",
                &format!("{property}: a custom property declared in a component; kachi does not read them yet"),
                "use the value where it is needed; a value shared by components is a token, in tokens.css",
            )),
            // the var() it reads are kept
            Item::Declaration { property, value, line } => match read_vars(value) {
                Some(names) => {
                    for name in names {
                        component.vars.push(Var {
                            property: property.clone(),
                            name,
                            line: *line,
                        });
                    }
                }
                None => diags.push(Diag::new(
                    file,
                    *line,
                    "var-syntax",
                    &format!("{property}: {value}: a var() that is not one name"),
                    "write var(--space-sm), with no fallback value: a token always has a value",
                )),
            },
            Item::Block { prelude, line, items } => {
                // @media (…) { … } is no selector: only what it holds is read
                if nested && !prelude.starts_with('@') {
                    match read_styled(prelude, *line) {
                        // append takes them out of the list read_styled made
                        Ok(mut styled) => component.styled.append(&mut styled),
                        Err(problem) => {
                            // a selector on several lines is shown on one
                            let selector = prelude.split_whitespace().collect::<Vec<&str>>().join(" ");
                            diags.push(Diag::new(
                                file,
                                *line,
                                "selector-syntax",
                                &format!("{selector}: {problem}"),
                                "a nested selector is & (the component's element) and what is asked of it: &[data-tone=\"info\"], &[data-strong], &:not([data-tone]), &:hover, &::before; to style another element, give it its own component",
                            ));
                        }
                    }
                }
                read_block(file, items, nested, component, diags);
            }
        }
    }
}

// a component's CSS is one rule, for its own element: the errors are added to diags
pub fn read_rules(file: &str, items: &[Item], component: &mut Component, diags: &mut Vec<Diag>) {
    let mut found = false;
    for item in items {
        match item {
            Item::Comment { .. } => {}
            Item::Declaration { property, line, .. } => diags.push(Diag::new(
                file,
                *line,
                "file-syntax",
                &format!("{property}: a declaration outside the component's rule"),
                "move it inside the rule",
            )),
            Item::Block { prelude, line, items } if prelude.starts_with('@') => {
                // @property --progress -> @property, --progress
                let mut words = prelude.split_whitespace();
                let at = words.next().unwrap_or_default();
                if at == "@property" {
                    component.registered.push(words.next().unwrap_or_default().to_string());
                }
                read_block(file, items, false, component, diags);
                if !GLOBAL_AT_RULES.contains(&at) {
                    diags.push(Diag::new(
                        file,
                        *line,
                        "file-syntax",
                        &format!("{at} beside the component's rule: only {} go there", GLOBAL_AT_RULES.join(", ")),
                        "move it inside the rule: CSS nesting reads @media (…) { … } there",
                    ));
                }
            }
            Item::Block { prelude, line, .. } if found => diags.push(Diag::new(
                file,
                *line,
                "file-syntax",
                &format!("{prelude}: a second rule"),
                "nest it inside the component's rule, starting with &: &[data-tone=\"info\"] { … }, &:hover { … }; to style another element, give it its own component",
            )),
            Item::Block { prelude, line, items } => {
                found = true;
                if let Err(diag) = read_root(file, prelude, *line, component) {
                    diags.push(diag);
                }
                read_block(file, items, true, component, diags);
            }
        }
    }
    if !found {
        diags.push(Diag::new(
            file,
            1,
            "file-syntax",
            &format!("{}: no rule for its element", component.name),
            &format!("write the element it renders and its name: span[data-component=\"{}\"] {{ … }}", component.name),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::parse_component;
    use crate::css::Styled;

    // the component of components/Card.css and the codes of the errors found while reading it
    fn parse_file(src: &str) -> (Component, Vec<&'static str>) {
        let mut diags = Vec::new();
        let component = parse_component("components/Card.css", src, &mut diags);
        (component, diags.iter().map(|diag| diag.code).collect())
    }

    // the same, from the doc comment alone: the rule of Card is added after it
    fn parse(doc: &str) -> (Component, Vec<&'static str>) {
        parse_file(&format!("{doc}section[data-component=\"Card\"] {{\n}}\n"))
    }

    #[test]
    fn reads_the_element_and_the_fixed_attributes() {
        let (component, codes) = parse_file("section[data-component=\"Card\"] {\n  color: red;\n}\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.element, "section");
        assert_eq!(component.fixed.len(), 0);
        let (component, codes) = parse_file("div[role=\"tab\"][aria-live=\"off\"][data-component=\"Card\"] {\n}\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.element, "div");
        assert_eq!(
            component.fixed,
            [
                Fixed { name: "role".to_string(), value: "tab".to_string() },
                Fixed { name: "aria-live".to_string(), value: "off".to_string() },
            ]
        );
    }

    #[test]
    fn accepts_global_at_rules_beside_the_rule() {
        let (_, codes) = parse_file("@property --progress {\n  syntax: \"<number>\";\n}\n@keyframes spin {\n  to { rotate: 1turn; }\n}\nsection[data-component=\"Card\"] {\n  @media (width < 600px) { gap: 0; }\n}\n");
        assert_eq!(codes.len(), 0);
    }

    #[test]
    fn reports_css_that_is_not_one_rule() {
        assert_eq!(parse_file("/**\n * A card.\n */\n").1, ["file-syntax"]);
        assert_eq!(parse("").1.len(), 0);
        assert_eq!(parse("section[data-component=\"Card\"] {\n}\n").1, ["file-syntax"]);
        assert_eq!(parse_file("h2 {\n}\n").1, ["selector-syntax"]);
        assert_eq!(parse("color: red;\n").1, ["file-syntax"]);
        assert_eq!(parse("@media (width < 600px) {\n}\n").1, ["file-syntax"]);
        // a file that is not well formed gives that error alone
        assert_eq!(parse_file("section[data-component=\"Card\"] {\n").1, ["css-syntax"]);
    }

    #[test]
    fn refuses_a_fixed_style() {
        assert_eq!(parse_file("div[style=\"color: red\"][data-component=\"Card\"] {\n}\n").1, ["selector-syntax"]);
    }

    #[test]
    fn refuses_a_fixed_data_attribute() {
        // with or without a variant or a flag of that name
        let (_, codes) = parse_file("/**\n * @variant tone info|danger\n */\nsection[data-tone=\"info\"][data-component=\"Card\"] {\n  &[data-tone=\"info\"], &[data-tone=\"danger\"] { gap: 0; }\n}\n");
        assert_eq!(codes, ["selector-syntax"]);
        assert_eq!(parse_file("section[data-testid=\"card\"][data-component=\"Card\"] {\n}\n").1, ["selector-syntax"]);
        assert_eq!(parse_file("section[data-strong=\"\"][data-component=\"Card\"] {\n}\n").1, ["selector-syntax"]);
    }

    #[test]
    fn reports_a_selector_that_is_not_the_component() {
        let rule = |selector: &str| parse_file(&format!("{selector} {{\n}}\n")).1;
        for selector in [
            "section",
            "[data-component=\"Card\"]",
            ".card",
            "section[data-component=Card]",
            "section[data-component=\"Card\"][role=\"tab\"]",
            "section[role=\"tab\"][role=\"tab\"][data-component=\"Card\"]",
            "section[data-component=\"Card\"]:hover",
            "div section[data-component=\"Card\"]",
            "SECTION[data-component=\"Card\"]",
        ] {
            assert_eq!(rule(selector), ["selector-syntax"], "{selector}");
        }
        assert_eq!(rule("section[data-component=\"card\"]"), ["invalid-name"]);
        assert_eq!(rule("section[data-component=\"Badge\"]"), ["wrong-name"]);
    }

    #[test]
    fn reads_the_attributes_the_css_styles() {
        let (component, codes) = parse_file("section[data-component=\"Card\"] {\n  gap: 0;\n  &[data-tone=\"info\"] {\n    &:hover { color: red; }\n    &[data-strong] { color: blue; }\n  }\n  @media (width < 600px) {\n    &:not([data-tone]) { gap: 1px; }\n  }\n}\n");
        assert_eq!(codes.len(), 0);
        let styled = |attribute: &str, value: Option<&str>, not: bool, line: usize| Styled {
            attribute: attribute.to_string(),
            value: value.map(|value| value.to_string()),
            not,
            line,
        };
        assert_eq!(
            component.styled,
            [
                styled("data-tone", Some("info"), false, 3),
                styled("data-strong", None, false, 5),
                styled("data-tone", None, true, 8),
            ]
        );
    }

    #[test]
    fn reports_a_nested_selector_kachi_does_not_read() {
        let (_, codes) = parse_file("section[data-component=\"Card\"] {\n  svg { color: red; }\n  & > h2 { color: red; }\n  @media print {\n    &[data-tone^=\"in\"] { gap: 0; }\n  }\n  &:hover { color: red; }\n}\n");
        assert_eq!(codes, ["selector-syntax"; 3]);
    }

    #[test]
    fn reads_the_vars_of_the_declarations() {
        let (component, codes) = parse_file("@property --progress {\n  syntax: \"<number>\";\n}\nsection[data-component=\"Card\"] {\n  padding: var(--space-sm) var(--space-md);\n  &:hover {\n    @media (width < 600px) {\n      inline-size: calc(var(--progress) * 1%);\n    }\n  }\n}\n");
        assert_eq!(codes.len(), 0);
        let var = |property: &str, name: &str, line: usize| Var {
            property: property.to_string(),
            name: name.to_string(),
            line,
        };
        assert_eq!(
            component.vars,
            [
                var("padding", "--space-sm", 5),
                var("padding", "--space-md", 5),
                var("inline-size", "--progress", 8),
            ]
        );
        assert_eq!(component.registered, ["--progress"]);
    }

    #[test]
    fn reports_a_var_or_a_custom_property_kachi_does_not_read() {
        let rule = |declaration: &str| parse_file(&format!("section[data-component=\"Card\"] {{\n  {declaration}\n}}\n")).1;
        assert_eq!(rule("padding: var(--space-sm, 8px);"), ["var-syntax"]);
        assert_eq!(rule("--card-gap: 8px;"), ["local-property"]);
        assert_eq!(rule("&:hover { --card-gap: var(--space-sm); }"), ["local-property"]);
    }
}
