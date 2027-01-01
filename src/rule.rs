// The CSS of a component, after its doc comment: one rule, for its own element.
//
//   input[type="checkbox"][data-component="checkbox"] {   the element, fixed attributes, the name
//     padding: var(--space-sm);                            a token
//     &[data-tone="info"] { … }                            a rule nested in it, about the same element
//     & > h2[data-slot="header"] { … }                     a part: a component of its own, in a place
//   }

use crate::component::{Component, Content, Fixed, Global, Place, SLOT_FIX, STYLE_FIX, STYLE_KEPT, Slot, Read, is_name, read_comment};
use crate::css::{Item, NO_AMPERSAND, OTHER_ELEMENT, read_selector, read_styled, read_vars, split_child};
use crate::diag::Diag;
use crate::doc::{DocLine, doc_lines};

// the at-rules that go beside a component's rule: what they declare is global to the page
const GLOBAL_AT_RULES: [&str; 3] = ["@keyframes", "@property", "@font-face"];

// the at-rules that go in it: when its styles hold, still about the same element
// a list of what is allowed: @scope (.card) { … } would style another element
const NESTED_AT_RULES: [&str; 4] = ["@media", "@container", "@supports", "@starting-style"];

// an at-rule and what follows its name: "@property --progress" -> ("@property", "--progress")
fn split_at_rule(prelude: &str) -> (&str, &str) {
    // not at the first space: @media(width < 600px) has none
    let after = |letter: char| !letter.is_ascii_alphabetic() && letter != '-' && letter != '@';
    let end = prelude.find(after).unwrap_or(prelude.len());
    (&prelude[..end], prelude[end..].trim())
}

// an at-rule in a component's rule that is not one of NESTED_AT_RULES
fn at_rule_error(file: &str, at: &str, line: usize) -> Diag {
    let fix = if GLOBAL_AT_RULES.contains(&at) {
        "move it beside the rule: a browser does not read it inside one"
    } else {
        "write what it holds in the rule itself: a component styles its own element and its parts"
    };
    let message = format!("{at} in the component's rule: only {} go there", NESTED_AT_RULES.join(", "));
    Diag::new(file, line, "file-syntax", &message, fix)
}

// what the selector of a component's rule says
struct Head {
    // the HTML element it renders: input
    element: String,
    // type="checkbox": what every instance has
    fixed: Vec<Fixed>,
    // checkbox; for a part, the name of its place: header
    name: String,
}

// the selector of a part, a component nested in its host's rule, without what ties it to the host:
// & > h2[data-slot="header"] -> h2[data-slot="header"]
// None for any other nested selector
fn part_selector(prelude: &str) -> Option<&str> {
    let child = prelude.strip_prefix('&')?.trim_start().strip_prefix('>')?;
    Some(child.trim_start())
}

// the selector of a component's rule: its element, its fixed attributes, then its name
// input[type="checkbox"][data-component="checkbox"]
// prelude: the selector as the file writes it, shown in the errors
// part: for a part, the same selector without its "& >"; None for the component of a file
// a part ends with its place instead of a name: h2[data-slot="header"]
fn read_head(file: &str, prelude: &str, part: Option<&str>, line: usize) -> Result<Head, Diag> {
    // the attribute that comes last, and names what the rule is for
    let key = if part.is_some() { "data-slot" } else { "data-component" };
    let fix = if part.is_some() {
        "another element is a part: & >, its element, then its slot: & > h2[data-slot=\"header\"]; an attribute every instance has goes between them, a state inside its rule: &:hover { … }"
    } else {
        "write the element, then the component: span[data-component=\"badge\"]; an attribute every instance has goes between them: input[type=\"checkbox\"][data-component=\"checkbox\"]"
    };
    let syntax_error = |problem: &str| Diag::new(file, line, "selector-syntax", &format!("{prelude}: {problem}"), fix);
    // unwrap_or: the part's selector when there is one, the whole prelude otherwise
    let Some(mut selector) = read_selector(part.unwrap_or(prelude)) else {
        return Err(syntax_error("not an element and its component"));
    };
    // named as an attribute of the browser is: h2, my-card, and foreignObject with the capital SVG gives it
    if !is_name(&selector.element, true) {
        return Err(syntax_error("the element is not named as HTML names it: h2, my-card; and foreignObject, as the browser spells it"));
    }
    // the last attribute names the component, or the place of the part
    let name = match selector.attributes.pop() {
        Some((attribute, Some(name))) if attribute == key => name,
        Some((attribute, None)) if attribute == key => {
            return Err(syntax_error(&format!("{key} has no name")));
        }
        // another attribute is last: the one expected is before it, or nowhere
        Some(_) if selector.attributes.iter().any(|(attribute, _)| attribute == key) => {
            return Err(syntax_error(&format!("{key} is not the last attribute")));
        }
        _ => return Err(syntax_error(&format!("no {key}"))),
    };
    // the ones before it are fixed, each written once
    let mut fixed: Vec<Fixed> = Vec::new();
    for (name, value) in selector.attributes {
        if name == key || fixed.iter().any(|other| other.name == name) {
            return Err(syntax_error(&format!("{name} is written twice")));
        }
        if name == "style" {
            return Err(Diag::new(file, line, "selector-syntax", &format!("{prelude}: {STYLE_KEPT}"), STYLE_FIX));
        }
        // a data-* attribute is declared and styled: the view chooses it, the selector fixes none
        if name.starts_with("data-") {
            return Err(Diag::new(
                file,
                line,
                "selector-syntax",
                &format!("{prelude}: {name} is fixed, and a data-* attribute is one the view chooses"),
                "remove it from the selector: what every instance has is styled in the rule itself, what the view chooses is an @attr: @attr data-tone info|danger",
            ));
        }
        fixed.push(Fixed { name, value });
    }
    // a place is named as HTML names things: lowercase letters and digits, in words joined by hyphens
    if part.is_some() {
        if !is_name(&name, false) {
            return Err(Diag::new(
                file,
                line,
                "invalid-name",
                &format!("{prelude}: \"{name}\" is not the name of a slot"),
                "the name of a slot is written as HTML writes it: lowercase letters and digits, in words joined by hyphens: header, header-row",
            ));
        }
    } else if !is_name(&name, false) {
        return Err(Diag::new(
            file,
            line,
            "invalid-name",
            &format!("{prelude}: \"{name}\" is not a component's name"),
            "a component is named as HTML writes names: lowercase letters and digits, in words joined by hyphens: card, date-picker",
        ));
    }
    Ok(Head { element: selector.element, fixed, name })
}

// a selector nested in a component's rule that kachi cannot read
fn nested_error(file: &str, prelude: &str, line: usize, problem: &str) -> Diag {
    // a selector on several lines is shown on one
    let selector = prelude.split_whitespace().collect::<Vec<&str>>().join(" ");
    // the fix is about what is wrong, and says only what applies to it
    let fix = match problem {
        OTHER_ELEMENT => "make it a part: & > h2[data-slot=\"header\"] { … }, with @slot in its comment; a component of its own is styled in its own file",
        NO_AMPERSAND => "start with &: &[data-tone=\"info\"], &[data-strong], &:hover, &::before; another element is a part: & > h2[data-slot=\"header\"] { … }",
        // the other problems say the form they expect: the fix lists what can follow &
        _ => "after & comes an attribute or a state: &[data-tone=\"info\"], &[data-strong], &:not([data-tone]), &:hover, &::before",
    };
    Diag::new(file, line, "selector-syntax", &format!("{selector}: {problem}"), fix)
}

// &[data-tone="danger"] > h2[data-slot="header"] { … }: the look of a part in a state of
// its host. false when the selector has no >, or is a list: it is not one of those
fn read_part_in_state(
    file: &str,
    prelude: &str,
    line: usize,
    items: &[Item],
    host: &mut Component,
    diags: &mut Vec<Diag>,
) -> bool {
    let Some((state, selector)) = split_child(prelude) else {
        return false;
    };
    // before the >: a state of the host, read as any selector nested in its rule
    match read_styled(state, line) {
        Ok(mut styled) => host.styled.append(&mut styled),
        Err(problem) => {
            diags.push(nested_error(file, prelude, line, problem));
            return true;
        }
    }
    // after it: a part, written as where it is declared
    let head = match read_head(file, prelude, Some(selector), line) {
        Ok(head) => head,
        Err(diag) => {
            diags.push(diag);
            return true;
        }
    };
    // iter_mut: the part found can be changed, where iter would only let it be read
    let declared = host.slots.iter_mut().find(|slot| {
        let part = &slot.component;
        slot.place.name == head.name && part.element == head.element && part.fixed == head.fixed
    });
    match declared {
        // what the rule holds is the part's: its declarations, its own nested rules
        Some(slot) => read_block(file, items, Within::Nested, &mut slot.component, diags),
        None => diags.push(Diag::new(
            file,
            line,
            "selector-syntax",
            &format!("{prelude}: {} has no part {selector} above", host.label),
            "declare the part first: & > h2[data-slot=\"header\"] { … }; its look in a state of its host comes after: &[data-tone=\"danger\"] > h2[data-slot=\"header\"] { … }",
        )),
    }
    true
}

// where a block is: what it can hold depends on it
// Copy: a value this small is handed over as a number is, and can still be used after
#[derive(Clone, Copy, PartialEq)]
enum Within {
    // the rule of a component, or of a part: its parts are declared here
    Rule,
    // a rule nested in that one, or a @media: about the same element, in a state
    Nested,
    // an at-rule beside the rule, as @keyframes: its blocks are no selectors
    Beside,
}

// What a block holds: its declarations, and the blocks in it.
fn read_block(file: &str, items: &[Item], within: Within, component: &mut Component, diags: &mut Vec<Diag>) {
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
                        component.reads.push(Read {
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
                // in @keyframes, the blocks are steps (from, 50%): nothing of theirs is a selector
                let nested = within != Within::Beside;
                if nested && prelude.starts_with('@') {
                    let (at, _) = split_at_rule(prelude);
                    if !NESTED_AT_RULES.contains(&at) {
                        diags.push(at_rule_error(file, at, *line));
                        // what it holds is not read: it goes with it
                        continue;
                    }
                }
                if nested {
                    // a part is a component of its own: what it holds is not the host's
                    if let Some(selector) = part_selector(prelude) {
                        let head = match read_head(file, prelude, Some(selector), *line) {
                            Ok(head) => head,
                            Err(diag) => {
                                diags.push(diag);
                                continue;
                            }
                        };
                        // a part is written once: a second rule for its place would be a second part
                        if let Some(first) = component.slots.iter().find(|slot| slot.place.name == head.name) {
                            diags.push(Diag::new(
                                file,
                                *line,
                                "duplicate",
                                &format!("{}: already a part of {}, line {}", head.name, component.label, first.place.line),
                                "write a part once: its own states and @media go inside its rule (&:hover { … }); a state of its host goes before the >: &[data-tone=\"danger\"] > h2[data-slot=\"header\"] { … }",
                            ));
                            continue;
                        }
                        // a part is declared in the rule itself: in &:hover or a @media, it would be one only there
                        if within == Within::Nested {
                            diags.push(Diag::new(
                                file,
                                *line,
                                "file-syntax",
                                &format!("{}: a part declared in a rule nested in the rule of {}", head.name, component.label),
                                &format!(
                                    "declare it in the rule of {0} itself; a @media goes inside the part's rule, a state of {0} before the >: &[data-tone=\"danger\"] > h2[data-slot=\"header\"] {{ … }}",
                                    component.label
                                ),
                            ));
                            continue;
                        }
                        // a slot is filled by one part: the same name again is a second declaration
                        if let Some(first) = component.slots.iter().find(|slot| slot.place.name == head.name) {
                            diags.push(Diag::new(
                                file,
                                *line,
                                "duplicate",
                                &format!("{prelude}: {} is already declared line {}", head.name, first.place.line),
                                "keep one of the two parts, or give this one another slot",
                            ));
                        }
                        // free content has no place among parts: said once, with the first part
                        if component.content != Content::None && component.slots.is_empty() {
                            diags.push(Diag::new(
                                file,
                                component.content_line,
                                "slots-and-content",
                                &format!("@content: {} takes free content, and has parts", component.label),
                                "keep the parts or @content; free content among parts is a part of its own, with @content in its comment",
                            ));
                        }
                        // it has no name, only its slot; the errors call it by what the file writes: header of card
                        let mut part = Component::new("", file);
                        part.label = format!("{} of {}", head.name, component.label);
                        part.element = head.element;
                        part.fixed = head.fixed;
                        let errors = diags.len();
                        read_comment(file, doc.unwrap_or_default(), &mut part, diags);
                        // every part says how many its slot takes; not said of a comment that has an error already
                        if part.slot_line == 0 && diags.len() == errors {
                            diags.push(Diag::new(
                                file,
                                *line,
                                "part-without-slot",
                                &format!("{prelude}: no @slot in its comment"),
                                &format!("in a comment right above the part, {SLOT_FIX}"),
                            ));
                        }
                        // a part is read as its host is: it can hold parts too
                        read_block(file, items, Within::Rule, &mut part, diags);
                        let place = Place {
                            name: head.name,
                            arity: part.slot_arity,
                            line: *line,
                        };
                        component.slots.push(Slot { place, component: part });
                        continue;
                    }
                    // a part in a state of its host; @media (width > 600px) has a > too
                    if !prelude.starts_with('@') && read_part_in_state(file, prelude, *line, items, component, diags) {
                        continue;
                    }
                }
                // @media (…) { … } is no selector: only what it holds is read
                if nested && !prelude.starts_with('@') {
                    match read_styled(prelude, *line) {
                        // append takes them out of the list read_styled made
                        Ok(mut styled) => component.styled.append(&mut styled),
                        Err(problem) => diags.push(nested_error(file, prelude, *line, problem)),
                    }
                }
                // what a nested rule holds is nested too; beside the rule, it stays beside
                let inner = if nested { Within::Nested } else { Within::Beside };
                read_block(file, items, inner, component, diags);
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
                let (at, name) = split_at_rule(prelude);
                if at == "@property" {
                    component.registered.push(name.to_string());
                }
                // a @font-face has no name: several can give the same family, one per weight
                if at == "@keyframes" || at == "@property" {
                    component.globals.push(Global {
                        rule: at.to_string(),
                        // @keyframes "pulse" is @keyframes pulse
                        name: name.trim_matches(['"', '\'']).to_string(),
                        line: *line,
                    });
                }
                read_block(file, items, Within::Beside, component, diags);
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
                "nest it inside the component's rule, starting with &: &[data-tone=\"info\"] { … }, &:hover { … }; another element is a part, nested too: & > h2[data-slot=\"header\"] { … }",
            )),
            Item::Block { prelude, line, items } => {
                found = true;
                match read_head(file, prelude, None, *line) {
                    // the file is named after its component: components/badge.css
                    Ok(head) if head.name != component.name => {
                        // components/Card.css: a name no selector can write, so only the file can change
                        let fix = if is_name(&component.name, false) {
                            format!("give both the same name: rename the file {}.css, or write [data-component=\"{}\"]", head.name, component.name)
                        } else {
                            format!("rename the file {}.css: a file is named after its component, as HTML writes names", head.name)
                        };
                        let message = format!("{prelude}: the rule is for {}, in the file of {}", head.name, component.name);
                        diags.push(Diag::new(file, *line, "wrong-name", &message, &fix));
                    }
                    Ok(head) => {
                        component.element = head.element;
                        component.fixed = head.fixed;
                    }
                    Err(diag) => diags.push(diag),
                }
                read_block(file, items, Within::Rule, component, diags);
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
    use crate::component::{Fixed, Arity, parse_component};
    use crate::css::Styled;

    // the component of components/card.css and the codes of the errors found while reading it
    fn parse_file(src: &str) -> (Component, Vec<&'static str>) {
        let mut diags = Vec::new();
        let component = parse_component("components/card.css", src, &mut diags);
        (component, diags.iter().map(|diag| diag.code).collect())
    }

    // the same, from the doc comment alone: the rule of card is added after it
    fn parse(doc: &str) -> (Component, Vec<&'static str>) {
        parse_file(&format!("{doc}section[data-component=\"card\"] {{\n}}\n"))
    }

    #[test]
    fn reads_the_element_and_the_fixed_attributes() {
        let (component, codes) = parse_file("section[data-component=\"card\"] {\n  color: red;\n}\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.element, "section");
        assert_eq!(component.fixed.len(), 0);
        let (component, codes) = parse_file("div[role=\"tab\"][aria-live=\"off\"][data-component=\"card\"] {\n}\n");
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
        let (component, codes) = parse_file("select[multiple][data-component=\"card\"] {\n}\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.fixed, [Fixed { name: "multiple".to_string(), value: None }]);
    }

    #[test]
    fn accepts_global_at_rules_beside_the_rule() {
        let (_, codes) = parse_file("@property --progress {\n  syntax: \"<number>\";\n}\n@keyframes spin {\n  to { rotate: 1turn; }\n}\nsection[data-component=\"card\"] {\n  @media (width < 600px) { gap: 0; }\n}\n");
        assert_eq!(codes.len(), 0);
    }

    #[test]
    fn accepts_in_the_rule_the_at_rules_about_its_element() {
        let codes = |at: &str| parse_file(&format!("section[data-component=\"card\"] {{\n  {at} {{ gap: 0; }}\n}}\n")).1;
        for at in ["@media (width < 600px)", "@media(width<600px)", "@container (width < 600px)", "@supports (gap: 0)", "@starting-style"] {
            assert_eq!(codes(at).len(), 0, "{at}");
        }
        // @scope styles another element; the others have no use here
        for at in ["@scope (.card)", "@layer card", "@nest &:hover", "@MEDIA print"] {
            assert_eq!(codes(at), ["file-syntax"], "{at}");
        }
        // in a state, in a part
        assert_eq!(codes("&:hover { @scope (.card) { gap: 0; } } @media print"), ["file-syntax"]);
        assert_eq!(codes("/** @slot one */ & > h2[data-slot=\"header\"] { @scope (.card) { gap: 0; } } @media print"), ["file-syntax"]);
    }

    #[test]
    fn says_to_move_keyframes_beside_the_rule() {
        let mut diags = Vec::new();
        parse_component("components/card.css", "section[data-component=\"card\"] {\n  @keyframes spin { to { rotate: 1turn; } }\n}\n", &mut diags);
        // one error: its steps are not read as selectors
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].message, "@keyframes in the component's rule: only @media, @container, @supports, @starting-style go there");
        assert!(diags[0].fix.starts_with("move it beside the rule"));
    }

    #[test]
    fn reports_css_that_is_not_one_rule() {
        assert_eq!(parse_file("/**\n * A card.\n */\n").1, ["file-syntax"]);
        assert_eq!(parse("").1.len(), 0);
        assert_eq!(parse("section[data-component=\"card\"] {\n}\n").1, ["file-syntax"]);
        assert_eq!(parse_file("h2 {\n}\n").1, ["selector-syntax"]);
        assert_eq!(parse("color: red;\n").1, ["file-syntax"]);
        assert_eq!(parse("@media (width < 600px) {\n}\n").1, ["file-syntax"]);
        // a file that is not well formed gives that error alone
        assert_eq!(parse_file("section[data-component=\"card\"] {\n").1, ["css-syntax"]);
    }

    #[test]
    fn refuses_a_fixed_style() {
        assert_eq!(parse_file("div[style=\"color: red\"][data-component=\"card\"] {\n}\n").1, ["selector-syntax"]);
        assert_eq!(parse_file("div[style][data-component=\"card\"] {\n}\n").1, ["selector-syntax"]);
    }

    #[test]
    fn reads_an_element_as_the_browser_names_it() {
        let codes = |element: &str| parse_file(&format!("{element}[data-component=\"card\"] {{\n}}\n")).1;
        // SVG has capitals, a custom element has hyphens
        for element in ["h2", "foreignObject", "clipPath", "my-card"] {
            assert_eq!(codes(element).len(), 0, "{element}");
        }
        for element in ["DIV", "Div", "2col", "my--card"] {
            assert_eq!(codes(element), ["selector-syntax"], "{element}");
        }
    }

    #[test]
    fn refuses_a_fixed_data_attribute() {
        // declared or not
        let (_, codes) = parse_file("/**\n * @attr data-tone info|danger\n */\nsection[data-tone=\"info\"][data-component=\"card\"] {\n  &[data-tone=\"info\"], &[data-tone=\"danger\"] { gap: 0; }\n}\n");
        assert_eq!(codes, ["selector-syntax"]);
        assert_eq!(parse_file("section[data-testid=\"card\"][data-component=\"card\"] {\n}\n").1, ["selector-syntax"]);
        assert_eq!(parse_file("section[data-strong=\"\"][data-component=\"card\"] {\n}\n").1, ["selector-syntax"]);
        assert_eq!(parse_file("section[data-strong][data-component=\"card\"] {\n}\n").1, ["selector-syntax"]);
    }

    #[test]
    fn reports_a_selector_that_is_not_the_component() {
        let rule = |selector: &str| parse_file(&format!("{selector} {{\n}}\n")).1;
        for selector in [
            "section",
            "[data-component=\"card\"]",
            ".card",
            "section[data-component=card]",
            "section[data-component]",
            "section[data-component=\"card\"][hidden]",
            "section[hidden][hidden][data-component=\"card\"]",
            "section[data-component=\"card\"][role=\"tab\"]",
            "section[role=\"tab\"][role=\"tab\"][data-component=\"card\"]",
            "section[data-component=\"card\"]:hover",
            "div section[data-component=\"card\"]",
            "SECTION[data-component=\"card\"]",
        ] {
            assert_eq!(rule(selector), ["selector-syntax"], "{selector}");
        }
        // a capital, an underscore
        assert_eq!(rule("section[data-component=\"Card\"]"), ["invalid-name"]);
        assert_eq!(rule("section[data-component=\"date_picker\"]"), ["invalid-name"]);
        assert_eq!(rule("section[data-component=\"badge\"]"), ["wrong-name"]);
    }

    #[test]
    fn says_how_to_give_a_file_and_its_rule_the_same_name() {
        let fix = |file: &str| {
            let mut diags = Vec::new();
            parse_component(file, "section[data-component=\"badge\"] {\n}\n", &mut diags);
            assert_eq!(diags[0].code, "wrong-name");
            diags[0].fix.clone()
        };
        assert_eq!(fix("components/card.css"), "give both the same name: rename the file badge.css, or write [data-component=\"card\"]");
        // Badge is no name for a component: the file is the one to rename
        assert_eq!(fix("components/Badge.css"), "rename the file badge.css: a file is named after its component, as HTML writes names");
    }

    #[test]
    fn reads_the_attributes_the_css_styles() {
        let (component, codes) = parse_file("section[data-component=\"card\"] {\n  gap: 0;\n  &[data-tone=\"info\"] {\n    &:hover { color: red; }\n    &[data-strong] { color: blue; }\n  }\n  @media (width < 600px) {\n    &:not([data-tone]) { gap: 1px; }\n  }\n}\n");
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
        let (_, codes) = parse_file("section[data-component=\"card\"] {\n  svg { color: red; }\n  & > h2 { color: red; }\n  @media print {\n    &[data-tone^=\"in\"] { gap: 0; }\n  }\n  &:hover { color: red; }\n}\n");
        assert_eq!(codes, ["selector-syntax"; 3]);
    }

    #[test]
    fn gives_a_nested_selector_the_fix_of_its_problem() {
        // the start of the fix for a nested selector of card
        let fix = |selector: &str| {
            let mut diags = Vec::new();
            parse_component("components/card.css", &format!("section[data-component=\"card\"] {{\n  {selector} {{ gap: 0; }}\n}}\n"), &mut diags);
            diags[0].fix.clone()
        };
        // another element, no &, and anything else kachi does not read after &
        assert!(fix("& section").starts_with("make it a part"));
        assert!(fix("svg").starts_with("start with &"));
        assert!(fix("&[data-tone^=\"in\"]").starts_with("after & comes"));
    }

    #[test]
    fn reads_the_selector_of_a_part() {
        assert_eq!(part_selector("& > h2[data-slot=\"header\"]"), Some("h2[data-slot=\"header\"]"));
        assert_eq!(part_selector("&>h2"), Some("h2"));
        // the component's own element, a descendant that is no child, another element
        assert_eq!(part_selector("&[data-tone=\"info\"]"), None);
        assert_eq!(part_selector("& h2"), None);
        assert_eq!(part_selector("h2"), None);
    }

    #[test]
    fn reads_a_part_as_a_component() {
        let (component, codes) = parse_file("/**\n * A card.\n */\nsection[data-component=\"card\"] {\n  gap: var(--space-sm);\n\n  /**\n   * A card's title.\n   * @slot optional\n   * @attr data-tone info|danger\n   */\n  & > h2[role=\"heading\"][data-slot=\"header\"] {\n    padding: var(--space-md);\n    &[data-tone=\"info\"] { color: red; }\n  }\n}\n");
        assert_eq!(codes.len(), 0);
        // what the part says and styles is not the host's
        assert_eq!(component.description, "A card.");
        assert_eq!(component.styled.len(), 0);
        assert_eq!(component.reads.len(), 1);
        assert_eq!(component.slots.len(), 1);
        let part = &component.slots[0].component;
        // it has no name; the errors call it by what the file writes
        assert_eq!((part.name.as_str(), part.label.as_str()), ("", "header of card"));
        assert_eq!(part.file, "components/card.css");
        assert_eq!(part.element, "h2");
        assert_eq!(part.fixed, [Fixed { name: "role".to_string(), value: Some("heading".to_string()) }]);
        assert_eq!(part.description, "A card's title.");
        // its place: the name from the selector, on its line; how many from the comment
        let place = &component.slots[0].place;
        assert_eq!((place.name.as_str(), place.arity, place.line), ("header", Arity::Optional, 12));
        assert_eq!((part.attrs[0].name.as_str(), part.attrs[0].line), ("data-tone", 10));
        assert_eq!((part.styled[0].attribute.as_str(), part.styled[0].line), ("data-tone", 14));
        assert_eq!((part.reads[0].name.as_str(), part.reads[0].line), ("--space-md", 13));
    }

    #[test]
    fn reads_a_part_in_a_part() {
        let (component, codes) = parse_file("@property --progress {\n  syntax: \"<number>\";\n}\ntable[data-component=\"card\"] {\n  /** @slot one */ & > thead[data-slot=\"head\"] {\n    /** @slot one */ & > tr[data-slot=\"row\"] {\n      /** @slot multiple */\n      & > th[data-slot=\"cells\"] {\n      }\n    }\n  }\n  /** @slot one */ & > tbody[data-slot=\"body\"] {\n    /** @slot multiple */\n    & > tr[data-slot=\"rows\"] {\n      /** @slot multiple */\n      & > td[data-slot=\"cells\"] {\n      }\n    }\n  }\n}\n@property --angle {\n  syntax: \"<angle>\";\n}\n");
        assert_eq!(codes.len(), 0);
        let names: Vec<&str> = component.slots.iter().map(|slot| slot.component.label.as_str()).collect();
        assert_eq!(names, ["head of card", "body of card"]);
        // the name of a slot is its host's own: cells twice, in two hosts, is two parts
        let row = &component.slots[0].component.slots[0].component;
        assert_eq!(row.slots[0].component.label, "cells of row of head of card");
        assert_eq!(component.slots[1].component.slots[0].component.slots[0].component.label, "cells of rows of body of card");
        // a @property of the file is one of its parts' too, written before the rule or after
        assert_eq!(row.registered, ["--progress", "--angle"]);
    }

    #[test]
    fn reads_the_comment_right_above_a_part() {
        // a declaration between them: the comment is not the part's
        let (component, codes) = parse_file("section[data-component=\"card\"] {\n  /**\n   * A card's title.\n   * @slot optional\n   */\n  gap: 0;\n  & > h2[data-slot=\"header\"] {\n  }\n}\n");
        assert_eq!(codes, ["part-without-slot"]);
        assert_eq!(component.slots[0].component.description, "");
        // a tag kachi cannot read is an error on its line, as in the comment of the file
        let (_, codes) = parse_file("section[data-component=\"card\"] {\n  /**\n   * @slot optional\n   * @attr\n   * @atr data-tone info|danger\n   */\n  & > h2[data-slot=\"header\"] {\n  }\n}\n");
        assert_eq!(codes, ["tag-syntax", "unknown-tag"]);
    }

    #[test]
    fn reports_a_part_that_does_not_say_how_many_its_slot_takes() {
        let part = |comment: &str| {
            let mut diags = Vec::new();
            parse_component("components/card.css", &format!("section[data-component=\"card\"] {{\n{comment}  & > h2[data-slot=\"header\"] {{\n  }}\n}}\n"), &mut diags);
            diags
        };
        assert_eq!(part("  /** @slot one */\n").len(), 0);
        // no comment, or one without @slot: said on the line of the part
        let diags = part("");
        assert_eq!((diags[0].code, diags[0].line), ("part-without-slot", 2));
        assert_eq!(diags[0].message, "& > h2[data-slot=\"header\"]: no @slot in its comment");
        assert!(diags[0].fix.starts_with("in a comment right above the part, write @slot one"));
        assert_eq!(part("  /** A title. */\n")[0].code, "part-without-slot");
        // a comment with an error has it fixed first
        let codes: Vec<&str> = part("  /** @slot */\n").iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["tag-syntax"]);
        let codes: Vec<&str> = part("  /** @attr */\n").iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["tag-syntax"]);
    }

    #[test]
    fn reads_the_slots_of_a_component_in_the_order_of_its_parts() {
        let part = |comment: &str, slot: &str| format!("  {comment}\n  & > div[data-slot=\"{slot}\"] {{\n  }}\n");
        let parts = [
            part("/** @slot optional */", "header"),
            part("/** @slot multiple */", "bodies"),
            part("/** @slot one */", "legend"),
        ]
        .concat();
        let (component, codes) = parse_file(&format!("section[data-component=\"card\"] {{\n{parts}}}\n"));
        assert_eq!(codes.len(), 0);
        // (name, how many)
        let slots: Vec<(&str, Arity)> = component
            .slots
            .iter()
            .map(|slot| (slot.place.name.as_str(), slot.place.arity))
            .collect();
        assert_eq!(
            slots,
            [
                ("header", Arity::Optional),
                ("bodies", Arity::Multiple),
                ("legend", Arity::One),
            ]
        );
        // the line of a slot is the line of its selector
        assert_eq!(component.slots[2].place.line, 9);
    }

    #[test]
    fn refuses_parts_in_a_component_with_free_content() {
        let mut diags = Vec::new();
        let src = "/**\n * A card.\n * @content\n */\nsection[data-component=\"card\"] {\n  /** @slot one */ & > h2[data-slot=\"header\"] {\n  }\n  /** @slot one */ & > div[data-slot=\"footer\"] {\n  }\n}\n";
        parse_component("components/card.css", src, &mut diags);
        // said once, on the line of @content
        let errors: Vec<(&str, usize)> = diags.iter().map(|diag| (diag.code, diag.line)).collect();
        assert_eq!(errors, [("slots-and-content", 3)]);
        // a part takes free content as any component does
        let (_, codes) = parse_file("section[data-component=\"card\"] {\n  /**\n   * @slot one\n   * @content text\n   */\n  & > h2[data-slot=\"header\"] {\n  }\n}\n");
        assert_eq!(codes.len(), 0);
    }

    #[test]
    fn reports_a_slot_written_twice() {
        // the errors of a card with the given tags and parts, as (code, line)
        let errors = |tags: &str, parts: &str| {
            let mut diags = Vec::new();
            let src = format!("/**\n{tags}\n */\nsection[data-component=\"card\"] {{\n{parts}\n}}\n");
            parse_component("components/card.css", &src, &mut diags);
            diags.iter().map(|diag| (diag.code, diag.line)).collect::<Vec<_>>()
        };
        let header = "/** @slot one */ & > h2[data-slot=\"header\"] {\n  }";
        let body = "& > div[data-slot=\"bodies\"] {\n  }";
        assert_eq!(errors(" * @attr data-strong boolean", &format!("  {header}\n  /** @slot multiple */\n  {body}")), []);
        // an attribute and a slot of the same name are two things for HTML
        assert_eq!(errors(" * @attr title string", "  /** @slot one */ & > h2[data-slot=\"title\"] {\n  }"), []);
        // a slot written a second time, for the same element or another, in the rule or in a @media
        assert_eq!(errors(" * A card.", &format!("  {header}\n  {header}")), [("duplicate", 7)]);
        assert_eq!(errors(" * A card.", &format!("  {header}\n  /** @slot one */ & > h3[data-slot=\"header\"] {{\n  }}")), [("duplicate", 7)]);
        assert_eq!(errors(" * A card.", &format!("  {header}\n  @media (width > 600px) {{\n    {header}\n  }}")), [("duplicate", 8)]);
        // two parts of the same element are two slots
        assert_eq!(errors(" * A card.", "  /** @slot one */ & > p[data-slot=\"hint\"] {\n  }\n  /** @slot one */ & > p[data-slot=\"error\"] {\n  }"), []);
    }

    #[test]
    fn reports_a_part_whose_selector_is_not_an_element_and_its_slot() {
        let part = |selector: &str| parse_file(&format!("section[data-component=\"card\"] {{\n  {selector} {{\n  }}\n}}\n")).1;
        for selector in [
            "& > h2",
            "& > H2[data-slot=\"header\"]",
            "& > h2[data-slot=\"header\"]:hover",
            "& > h2[data-slot=\"header\"], & > h3[data-slot=\"title\"]",
            "& h2[data-slot=\"header\"]",
            "& > h2[data-slot]",
            "& > h2[data-slot=\"header\"][role=\"heading\"]",
            // a part has a slot, not a name
            "& > h2[data-component=\"card-header\"]",
        ] {
            assert_eq!(part(selector), ["selector-syntax"], "{selector}");
        }
        // the name of a slot is written as HTML writes names
        assert_eq!(part("& > h2[data-slot=\"Header\"]"), ["invalid-name"]);
        assert_eq!(part("& > h2[data-slot=\"cardHeader\"]"), ["invalid-name"]);
        assert_eq!(part("/** @slot one */ & > h2[data-slot=\"card-header\"]").len(), 0);
        // the error shows the selector as written, and how a part is written
        let mut diags = Vec::new();
        parse_component("components/card.css", "section[data-component=\"card\"] {\n  & > h2 {\n  }\n}\n", &mut diags);
        assert_eq!(diags[0].message, "& > h2: no data-slot");
        assert!(diags[0].fix.starts_with("another element is a part"));
    }

    #[test]
    fn refuses_a_part_declared_in_a_nested_rule() {
        // a card whose rule holds the given text
        let card = |text: &str| parse_file(&format!("section[data-component=\"card\"] {{\n{text}\n}}\n")).1;
        let header = "/** @slot one */ & > h2[data-slot=\"header\"] {\n}";
        assert_eq!(card(header).len(), 0);
        // in a state, in a @media: it would be a part only there
        assert_eq!(card(&format!("&:hover {{\n{header}\n}}")), ["file-syntax"]);
        assert_eq!(card(&format!("@media (width > 600px) {{\n{header}\n}}")), ["file-syntax"]);
        // the same for a part of a part, in a state of its host
        let icon = "/** @slot one */ & > span[data-slot=\"icon\"] {\n}";
        assert_eq!(card(&format!("{header}\n&:hover > h2[data-slot=\"header\"] {{\n{icon}\n}}")), ["file-syntax"]);
        // the rule of a part is one where its own parts are declared
        assert_eq!(card(&format!("/** @slot one */ & > h2[data-slot=\"header\"] {{\n{icon}\n}}")).len(), 0);
    }

    #[test]
    fn reads_a_part_in_a_state_of_its_host() {
        let (component, codes) = parse_file("/**\n * @attr data-tone info|danger\n */\nsection[data-component=\"card\"] {\n  /** @slot one */\n  & > h2[data-slot=\"header\"] {\n    margin: 0;\n  }\n  &[data-tone=\"danger\"] > h2[data-slot=\"header\"] {\n    padding: var(--space-md);\n    &:hover {\n      gap: var(--space-sm);\n    }\n  }\n}\n");
        assert_eq!(codes.len(), 0);
        // before the >: a style of the host's
        assert_eq!((component.styled[0].attribute.as_str(), component.styled[0].line), ("data-tone", 9));
        // what the rule holds is the part's, and the part is still one
        assert_eq!(component.slots.len(), 1);
        let part = &component.slots[0].component;
        let vars: Vec<(&str, usize)> = part.reads.iter().map(|read| (read.name.as_str(), read.line)).collect();
        assert_eq!(vars, [("--space-md", 10), ("--space-sm", 12)]);
    }

    #[test]
    fn reports_a_state_for_a_part_the_host_does_not_have() {
        // a card with a header, then a rule with the given selector
        let rule = |selector: &str| {
            parse_file(&format!("section[data-component=\"card\"] {{\n  /** @slot one */ & > h2[data-slot=\"header\"] {{\n  }}\n  {selector} {{\n  }}\n}}\n")).1
        };
        assert_eq!(rule("&:hover > h2[data-slot=\"header\"]").len(), 0);
        // inside a @media too, whose own > is no child
        assert_eq!(rule("@media (width > 600px) {\n  &:hover>h2[data-slot=\"header\"] {\n  }\n}\n/** @slot one */ & > p[data-slot=\"note\"]").len(), 0);
        for selector in [
            // another slot, another element, no slot
            "&:hover > h3[data-slot=\"title\"]",
            "&:hover > h3[data-slot=\"header\"]",
            "&:hover > h2",
            // not a state of the host
            "& p > h2[data-slot=\"header\"]",
            // not a child, a list, a part further down
            "&:hover + h2[data-slot=\"header\"]",
            "&[data-a] > h2[data-slot=\"header\"], &[data-b] > h2[data-slot=\"header\"]",
            "&:hover > h2[data-slot=\"header\"] > span[data-slot=\"icon\"]",
        ] {
            assert_eq!(rule(selector), ["selector-syntax"], "{selector}");
        }
        // the part is declared first
        let (_, codes) = parse_file("section[data-component=\"card\"] {\n  &:hover > h2[data-slot=\"header\"] {\n  }\n  /** @slot one */ & > h2[data-slot=\"header\"] {\n  }\n}\n");
        assert_eq!(codes, ["selector-syntax"]);
    }

    #[test]
    fn reads_the_vars_of_the_declarations() {
        let (component, codes) = parse_file("@property --progress {\n  syntax: \"<number>\";\n}\nsection[data-component=\"card\"] {\n  padding: var(--space-sm) var(--space-md);\n  &:hover {\n    @media (width < 600px) {\n      inline-size: calc(var(--progress) * 1%);\n    }\n  }\n}\n");
        assert_eq!(codes.len(), 0);
        let read = |property: &str, name: &str, line: usize| Read {
            property: property.to_string(),
            name: name.to_string(),
            line,
        };
        assert_eq!(
            component.reads,
            [
                read("padding", "--space-sm", 5),
                read("padding", "--space-md", 5),
                read("inline-size", "--progress", 8),
            ]
        );
        assert_eq!(component.registered, ["--progress"]);
    }

    #[test]
    fn reports_a_var_or_a_custom_property_kachi_does_not_read() {
        let rule = |declaration: &str| parse_file(&format!("section[data-component=\"card\"] {{\n  {declaration}\n}}\n")).1;
        assert_eq!(rule("padding: var(--space-sm, 8px);"), ["var-syntax"]);
        assert_eq!(rule("--card-gap: 8px;"), ["local-property"]);
        assert_eq!(rule("&:hover { --card-gap: var(--space-sm); }"), ["local-property"]);
    }
}
