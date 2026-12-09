// The CSS of a component, after its doc comment: one rule, for its own element.
//
//   input[type="checkbox"][data-component="Checkbox"] {   the element, fixed attributes, the name
//     padding: var(--space-sm);                            a token
//     &[data-tone="info"] { … }                            a rule nested in it, about the same element
//   }

use crate::component::{Component, Content, Fixed, STYLE_FIX, STYLE_KEPT, Slot, Var, is_component_name, read_comment};
use crate::css::{Item, read_selector, read_styled, read_vars};
use crate::diag::Diag;
use crate::doc::{DocLine, doc_lines};

// the at-rules that go beside a component's rule: what they declare is global to the page
const GLOBAL_AT_RULES: [&str; 3] = ["@keyframes", "@property", "@font-face"];

// what the selector of a component's rule says
struct Head {
    // the HTML element it renders: input
    element: String,
    // type="checkbox": what every instance has
    fixed: Vec<Fixed>,
    // Checkbox
    name: String,
}

// the selector of a component's rule: its element, its fixed attributes, then its name
// input[type="checkbox"][data-component="Checkbox"]
fn read_head(file: &str, prelude: &str, line: usize) -> Result<Head, Diag> {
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
        Some((attribute, Some(name))) if attribute == "data-component" => name,
        Some((attribute, None)) if attribute == "data-component" => {
            return Err(syntax_error("data-component has no name"));
        }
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
    Ok(Head { element: selector.element, fixed, name })
}

// the selector of a part, a component nested in its host's rule, without what ties it to the host:
// & > h2[data-component="CardHeader"] -> h2[data-component="CardHeader"]
// None for any other nested selector
fn part_selector(prelude: &str) -> Option<&str> {
    let child = prelude.strip_prefix('&')?.trim_start().strip_prefix('>')?;
    Some(child.trim_start())
}

// What a block holds: its declarations, and the blocks in it.
// nested: the blocks are rules nested in the component's rule, so their selectors are read;
// not so in @keyframes, beside the rule.
fn read_block(file: &str, items: &[Item], nested: bool, component: &mut Component, diags: &mut Vec<Diag>) {
    // the doc comment right above the item being read
    let mut above: Option<Vec<DocLine>> = None;
    for item in items {
        // take leaves None in its place: a comment is for the item that follows it, and no other
        let doc = above.take();
        match item {
            Item::Comment { text, line } => above = doc_lines(text, *line),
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
                if nested {
                    // a part is a component of its own: what it holds is not the host's
                    if let Some(selector) = part_selector(prelude) {
                        match read_head(file, selector, *line) {
                            Ok(head) => {
                                let mut part = Component::new(&head.name, file);
                                part.element = head.element;
                                part.fixed = head.fixed;
                                read_comment(file, doc.unwrap_or_default(), &mut part, diags);
                                match &part.place {
                                    Some(place) => {
                                        // free content has no place among parts: said once, with the first part
                                        if component.content != Content::None && component.slots.is_empty() {
                                            diags.push(Diag::new(
                                                file,
                                                component.content_line,
                                                "slots-and-content",
                                                &format!("@content: {} takes free content, and has parts", component.name),
                                                "keep the parts or @content; free content among parts is a part of its own, with @content in its comment",
                                            ));
                                        }
                                        // the place is a name of the host's, as its variants, flags and attributes are
                                        match component.names.iter().find(|(other, _)| *other == place.name) {
                                            Some((_, first)) => diags.push(Diag::new(
                                                file,
                                                place.line,
                                                "duplicate",
                                                &format!("@slot {0}: {0} is already declared line {first}", place.name),
                                                "rename one of them: variants, flags, attributes and slots share their names",
                                            )),
                                            None => component.names.push((place.name.clone(), place.line)),
                                        }
                                    }
                                    // without a place, the host cannot say where the part goes
                                    None => diags.push(Diag::new(
                                        file,
                                        *line,
                                        "slot-host",
                                        &format!("{}: a part of {} with no @slot", part.name, component.name),
                                        "name its place in a doc comment right above it: /** @slot header */ (@slot header?: can be left empty; @slot bodies+: one or more; @slot items*: any number)",
                                    )),
                                }
                                // a part is read as its host is: it can hold parts too
                                read_block(file, items, true, &mut part, diags);
                                // take: the place leaves the part, for the slot that holds them both
                                if let Some(place) = part.place.take() {
                                    component.slots.push(Slot { place, component: part });
                                }
                            }
                            Err(diag) => diags.push(diag),
                        }
                        continue;
                    }
                }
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
                                "a nested selector is & (the component's element) and what is asked of it: &[data-tone=\"info\"], &[data-strong], &:not([data-tone]), &:hover, &::before; another element is a part, a component nested in the rule: & > h2[data-component=\"CardHeader\"] { … }",
                            ));
                        }
                    }
                }
                read_block(file, items, nested, component, diags);
            }
        }
    }
}

// a @property beside the rule is the file's: its parts read it too, however deep
fn share_registered(slots: &mut [Slot], registered: &[String]) {
    for slot in slots {
        slot.component.registered = registered.to_vec();
        share_registered(&mut slot.component.slots, registered);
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
                "nest it inside the component's rule, starting with &: &[data-tone=\"info\"] { … }, &:hover { … }; another element is a part, nested too: & > h2[data-component=\"CardHeader\"] { … }",
            )),
            Item::Block { prelude, line, items } => {
                found = true;
                match read_head(file, prelude, *line) {
                    // the file is named after its component: components/Badge.css
                    Ok(head) if head.name != component.name => diags.push(Diag::new(
                        file,
                        *line,
                        "wrong-name",
                        &format!("{prelude}: the rule is for {}, in the file of {}", head.name, component.name),
                        &format!(
                            "give both the same name: rename the file {}.css, or write [data-component=\"{}\"]",
                            head.name, component.name
                        ),
                    )),
                    Ok(head) => {
                        component.element = head.element;
                        component.fixed = head.fixed;
                    }
                    Err(diag) => diags.push(diag),
                }
                read_block(file, items, true, component, diags);
            }
        }
    }
    // once the whole file is read: a @property can be written after the rule
    share_registered(&mut component.slots, &component.registered);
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
    use crate::component::{Fixed, parse_component};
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
                Fixed { name: "role".to_string(), value: Some("tab".to_string()) },
                Fixed { name: "aria-live".to_string(), value: Some("off".to_string()) },
            ]
        );
        // an attribute with no value: it is there on every instance
        let (component, codes) = parse_file("select[multiple][data-component=\"Card\"] {\n}\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.fixed, [Fixed { name: "multiple".to_string(), value: None }]);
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
        assert_eq!(parse_file("div[style][data-component=\"Card\"] {\n}\n").1, ["selector-syntax"]);
    }

    #[test]
    fn refuses_a_fixed_data_attribute() {
        // with or without a variant or a flag of that name
        let (_, codes) = parse_file("/**\n * @variant tone info|danger\n */\nsection[data-tone=\"info\"][data-component=\"Card\"] {\n  &[data-tone=\"info\"], &[data-tone=\"danger\"] { gap: 0; }\n}\n");
        assert_eq!(codes, ["selector-syntax"]);
        assert_eq!(parse_file("section[data-testid=\"card\"][data-component=\"Card\"] {\n}\n").1, ["selector-syntax"]);
        assert_eq!(parse_file("section[data-strong=\"\"][data-component=\"Card\"] {\n}\n").1, ["selector-syntax"]);
        assert_eq!(parse_file("section[data-strong][data-component=\"Card\"] {\n}\n").1, ["selector-syntax"]);
    }

    #[test]
    fn reports_a_selector_that_is_not_the_component() {
        let rule = |selector: &str| parse_file(&format!("{selector} {{\n}}\n")).1;
        for selector in [
            "section",
            "[data-component=\"Card\"]",
            ".card",
            "section[data-component=Card]",
            "section[data-component]",
            "section[data-component=\"Card\"][hidden]",
            "section[hidden][hidden][data-component=\"Card\"]",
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
    fn reads_the_selector_of_a_part() {
        assert_eq!(part_selector("& > h2[data-component=\"CardHeader\"]"), Some("h2[data-component=\"CardHeader\"]"));
        assert_eq!(part_selector("&>h2"), Some("h2"));
        // the component's own element, a descendant that is no child, another element
        assert_eq!(part_selector("&[data-tone=\"info\"]"), None);
        assert_eq!(part_selector("& h2"), None);
        assert_eq!(part_selector("h2"), None);
    }

    #[test]
    fn reads_a_part_as_a_component() {
        let (component, codes) = parse_file("/**\n * A card.\n */\nsection[data-component=\"Card\"] {\n  gap: var(--space-sm);\n\n  /**\n   * A card's title.\n   * @slot header?\n   * @variant tone info\n   */\n  & > h2[role=\"heading\"][data-component=\"CardHeader\"] {\n    padding: var(--space-md);\n    &[data-tone=\"info\"] { color: red; }\n  }\n}\n");
        assert_eq!(codes.len(), 0);
        // what the part says and styles is not the host's
        assert_eq!(component.description, "A card.");
        assert_eq!(component.styled.len(), 0);
        assert_eq!(component.vars.len(), 1);
        assert_eq!(component.slots.len(), 1);
        let part = &component.slots[0].component;
        assert_eq!(part.name, "CardHeader");
        assert_eq!(part.file, "components/Card.css");
        assert_eq!(part.element, "h2");
        assert_eq!(part.fixed, [Fixed { name: "role".to_string(), value: Some("heading".to_string()) }]);
        assert_eq!(part.description, "A card's title.");
        // its place is the slot's, and no longer the part's
        let place = &component.slots[0].place;
        assert_eq!((place.name.as_str(), place.optional, place.multiple, place.line), ("header", true, false, 9));
        assert!(part.place.is_none());
        assert_eq!((part.variants[0].name.as_str(), part.variants[0].line), ("tone", 10));
        assert_eq!((part.styled[0].attribute.as_str(), part.styled[0].line), ("data-tone", 14));
        assert_eq!((part.vars[0].name.as_str(), part.vars[0].line), ("--space-md", 13));
    }

    #[test]
    fn reads_a_part_in_a_part() {
        let (component, codes) = parse_file("@property --progress {\n  syntax: \"<number>\";\n}\ntable[data-component=\"Card\"] {\n  /** @slot head */\n  & > thead[data-component=\"TableHead\"] {\n    /** @slot row */\n    & > tr[data-component=\"TableHeadRow\"] {\n    }\n  }\n  /** @slot body */\n  & > tbody[data-component=\"TableBody\"] {\n  }\n}\n@property --angle {\n  syntax: \"<angle>\";\n}\n");
        assert_eq!(codes.len(), 0);
        let names: Vec<&str> = component.slots.iter().map(|slot| slot.component.name.as_str()).collect();
        assert_eq!(names, ["TableHead", "TableBody"]);
        let row = &component.slots[0].component.slots[0].component;
        assert_eq!(row.name, "TableHeadRow");
        // a @property of the file is one of its parts' too, written before the rule or after
        assert_eq!(row.registered, ["--progress", "--angle"]);
    }

    #[test]
    fn reads_the_comment_right_above_a_part() {
        // a declaration between them: the comment is not the part's
        let (component, codes) = parse_file("section[data-component=\"Card\"] {\n  /**\n   * A card's title.\n   * @slot header\n   */\n  gap: 0;\n  & > h2[data-component=\"CardHeader\"] {\n  }\n}\n");
        assert_eq!(codes, ["slot-host"]);
        assert_eq!(component.slots.len(), 0);
        // a tag kachi cannot read is an error on its line, as in the comment of the file
        let (_, codes) = parse_file("section[data-component=\"Card\"] {\n  /**\n   * @slot header\n   * @flag\n   * @varaint tone info\n   */\n  & > h2[data-component=\"CardHeader\"] {\n  }\n}\n");
        assert_eq!(codes, ["tag-syntax", "unknown-tag"]);
    }

    #[test]
    fn reads_the_slots_of_a_component_in_the_order_of_its_parts() {
        let part = |slot: &str, name: &str| format!("  /** @slot {slot} */\n  & > div[data-component=\"{name}\"] {{\n  }}\n");
        let parts = [part("header? - The title.", "CardHeader"), part("bodies+", "CardBody"), part("items*", "ListItem"), part("legend", "Legend")].concat();
        let (component, codes) = parse_file(&format!("section[data-component=\"Card\"] {{\n{parts}}}\n"));
        assert_eq!(codes.len(), 0);
        // (name, component, optional, multiple): the four signs
        let slots: Vec<(&str, &str, bool, bool)> = component
            .slots
            .iter()
            .map(|slot| (slot.place.name.as_str(), slot.component.name.as_str(), slot.place.optional, slot.place.multiple))
            .collect();
        assert_eq!(
            slots,
            [
                ("header", "CardHeader", true, false),
                ("bodies", "CardBody", false, true),
                ("items", "ListItem", true, true),
                ("legend", "Legend", false, false),
            ]
        );
        assert_eq!((component.slots[0].place.doc.as_str(), component.slots[3].place.line), ("The title.", 11));
    }

    #[test]
    fn refuses_parts_in_a_component_with_free_content() {
        let mut diags = Vec::new();
        let src = "/**\n * A card.\n * @content\n */\nsection[data-component=\"Card\"] {\n  /** @slot header */\n  & > h2[data-component=\"CardHeader\"] {\n  }\n  /** @slot footer */\n  & > div[data-component=\"CardFooter\"] {\n  }\n}\n";
        parse_component("components/Card.css", src, &mut diags);
        // said once, on the line of @content
        let errors: Vec<(&str, usize)> = diags.iter().map(|diag| (diag.code, diag.line)).collect();
        assert_eq!(errors, [("slots-and-content", 3)]);
        // a part takes free content as any component does
        let (_, codes) = parse_file("section[data-component=\"Card\"] {\n  /**\n   * @slot header\n   * @content text\n   */\n  & > h2[data-component=\"CardHeader\"] {\n  }\n}\n");
        assert_eq!(codes.len(), 0);
    }

    #[test]
    fn reports_a_part_without_a_place_or_with_a_name_already_taken() {
        // the errors of a Card with the given tags and parts, as (code, line)
        let errors = |tags: &str, parts: &str| {
            let mut diags = Vec::new();
            let src = format!("/**\n{tags}\n */\nsection[data-component=\"Card\"] {{\n{parts}\n}}\n");
            parse_component("components/Card.css", &src, &mut diags);
            diags.iter().map(|diag| (diag.code, diag.line)).collect::<Vec<_>>()
        };
        let header = "& > h2[data-component=\"CardHeader\"] {\n  }";
        let body = "& > div[data-component=\"CardBody\"] {\n  }";
        assert_eq!(errors(" * @flag strong", &format!("  /** @slot header? */\n  {header}\n  /** @slot bodies+ */\n  {body}")), []);
        // no comment, or a comment without @slot: on the line of the part
        assert_eq!(errors(" * A card.", &format!("  {header}")), [("slot-host", 5)]);
        assert_eq!(errors(" * A card.", &format!("  /** A title. */\n  {header}")), [("slot-host", 6)]);
        // the name of a flag of the host, the name of another place: on the line of @slot
        assert_eq!(errors(" * @flag strong", &format!("  /** @slot strong */\n  {header}")), [("duplicate", 5)]);
        assert_eq!(errors(" * A card.", &format!("  /** @slot header */\n  {header}\n  /** @slot header */\n  {body}")), [("duplicate", 8)]);
    }

    #[test]
    fn reports_a_part_whose_selector_is_not_a_component() {
        let part = |selector: &str| parse_file(&format!("section[data-component=\"Card\"] {{\n  {selector} {{\n  }}\n}}\n")).1;
        for selector in [
            "& > h2",
            "& > H2[data-component=\"CardHeader\"]",
            "& > h2[data-component=\"CardHeader\"]:hover",
            "& > h2[data-component=\"CardHeader\"], & > h3[data-component=\"CardTitle\"]",
            "& h2[data-component=\"CardHeader\"]",
        ] {
            assert_eq!(part(selector), ["selector-syntax"], "{selector}");
        }
        assert_eq!(part("& > h2[data-component=\"cardHeader\"]"), ["invalid-name"]);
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
