use serde::Serialize;

use crate::css::{Item, Styled, read_css, read_selector, read_styled, read_vars};
use crate::diag::Diag;
use crate::doc::{DocLine, doc_lines};
use crate::suggest::did_you_mean;

// the at-rules that go beside a component's rule: what they declare is global to the page
const GLOBAL_AT_RULES: [&str; 3] = ["@keyframes", "@property", "@font-face"];

// the tags a doc comment can use
const TAGS: [&str; 7] = [
    "@variant", "@flag", "@attr", "@slot", "@content", "@host", "@example",
];

// a variant from the doc comment: @variant tone info|danger
#[derive(Debug, Serialize)]
pub struct Variant {
    pub name: String,
    // @variant size? sm|lg: the attribute can be left out
    pub optional: bool,
    pub values: Vec<String>,
    // the text after the hyphen: @variant tone info|danger - The severity.
    pub doc: String,
    // in the component's file, from 1
    pub line: usize,
}

// a flag from the doc comment, present or absent: @flag strong
#[derive(Debug, Serialize)]
pub struct Flag {
    pub name: String,
    pub doc: String,
    pub line: usize,
}

// an attribute from the doc comment: @attr value string
#[derive(Debug, Serialize)]
pub struct Attr {
    pub name: String,
    // @attr placeholder? string: the attribute can be left out
    pub optional: bool,
    // its type as written: string, boolean, or a set of values (lazy|eager)
    // (type is a reserved word in Rust: the field is kind here, "type" in JSON)
    #[serde(rename = "type")]
    pub kind: String,
    pub doc: String,
    pub line: usize,
}

// a named place for another component: @slot header? CardHeader
#[derive(Debug, Serialize)]
pub struct Slot {
    // the name the component gives the place: header
    pub name: String,
    // @slot header? CardHeader: the slot can be left empty
    pub optional: bool,
    // the component that fills it: CardHeader
    pub component: String,
    // @slot bodies CardBody+: the slot takes several of them
    pub multiple: bool,
    pub doc: String,
    pub line: usize,
}

// the free content a component takes between its tags
// in JSON: "none", "any", "text"
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Content {
    // no @content line
    None,
    // @content
    Any,
    // @content text
    Text,
}

// an attribute written in the component's selector: every instance has it, with that value
#[derive(Debug, PartialEq, Serialize)]
pub struct Fixed {
    pub name: String,
    pub value: String,
}

// a custom property read by a declaration: padding: var(--space-sm)
#[derive(Debug, PartialEq)]
pub struct Var {
    // padding
    pub property: String,
    // --space-sm
    pub name: String,
    pub line: usize,
}

// what kachi understood of a component's file
#[derive(Serialize)]
pub struct Component {
    // Badge
    pub name: String,
    // its name in the design system: components/Badge.css
    pub file: String,
    // the HTML element it renders: span
    pub element: String,
    // input[type="checkbox"][data-component="Checkbox"]: type is fixed
    pub fixed: Vec<Fixed>,
    // the text before the first tag
    pub description: String,
    pub variants: Vec<Variant>,
    pub flags: Vec<Flag>,
    pub attrs: Vec<Attr>,
    // in the order they are rendered: the order of the @slot lines
    pub slots: Vec<Slot>,
    pub content: Content,
    // the text after the hyphen: @content text - The label.
    #[serde(rename = "contentDoc")]
    pub content_doc: String,
    // @host Card: the only components that render this one; empty for a component of its own
    pub hosts: Vec<String>,
    // the line of @host, for the errors about it: not in the JSON
    #[serde(skip)]
    pub host_line: usize,
    // the attributes the CSS styles, checked against the doc comment: not in the JSON
    #[serde(skip)]
    pub styled: Vec<Styled>,
    // the var() of its declarations, checked against tokens.css: not in the JSON
    #[serde(skip)]
    pub vars: Vec<Var>,
    // @property --progress beside the rule: a custom property of its own, not a token
    #[serde(skip)]
    pub registered: Vec<String>,
}

// size? -> ("size", true): a ? after a name makes it optional
fn split_optional(name: &str) -> (&str, bool) {
    match name.strip_suffix('?') {
        Some(name) => (name, true),
        None => (name, false),
    }
}

// tone, ariaLabel; with hyphens allowed, aria-label: what a variant, a flag, an attribute
// or a slot can be called
fn is_name(word: &str, hyphens: bool) -> bool {
    let mut letters = word.chars();
    // an empty word has no first letter: it is not a name
    letters.next().is_some_and(|first| first.is_ascii_lowercase())
        && letters.all(|letter| letter.is_ascii_alphanumeric() || (hyphens && letter == '-'))
}

// Card, CardHeader: what a component can be called
fn is_component_name(word: &str) -> bool {
    let mut letters = word.chars();
    letters.next().is_some_and(|first| first.is_ascii_uppercase())
        && letters.all(|letter| letter.is_ascii_alphanumeric())
}

// an error on a line of the doc comment
fn doc_error(file: &str, doc: &DocLine, code: &'static str, problem: &str, fix: &str) -> Diag {
    // the line as written, then what is wrong with it
    Diag::new(file, doc.line, code, &format!("{}: {problem}", doc.text), fix)
}

// the text about a tag: what follows a hyphen, after the words the tag takes
// next: the first word after those, then the words left on the line
fn read_doc(
    file: &str,
    doc: &DocLine,
    next: Option<&str>,
    words: std::str::SplitWhitespace,
) -> Result<String, Diag> {
    let fix = "text about a tag goes after a hyphen: @flag strong - Draws the eye.";
    match next {
        // nothing after the declaration: no text
        None => Ok(String::new()),
        Some("-") => {
            let text = words.collect::<Vec<&str>>().join(" ");
            if text.is_empty() {
                return Err(doc_error(file, doc, "doc-syntax", "no text after the hyphen", fix));
            }
            Ok(text)
        }
        // without the hyphen, a word too many would pass for text: @variant tone info | danger
        Some(word) => Err(doc_error(
            file,
            doc,
            "doc-syntax",
            &format!("\"{word}\" after the declaration, without a hyphen"),
            fix,
        )),
    }
}

// a tag's line that kachi cannot read: what is wrong, and how to write it
fn syntax_error(file: &str, doc: &DocLine, tag: &str) -> Diag {
    let (code, problem, fix) = match tag {
        "@variant" => (
            "variant-syntax",
            "not a name and its values",
            "write @variant tone info|danger (the values separated by |; @variant size? sm|lg: optional)",
        ),
        "@flag" => ("flag-syntax", "no name", "write @flag strong"),
        "@attr" => (
            "attr-syntax",
            "not a name and its type",
            "write @attr value string (@attr placeholder? string: optional)",
        ),
        "@slot" => (
            "slot-syntax",
            "not a name and its component",
            "write @slot header CardHeader (@slot header? CardHeader: can be left empty; @slot bodies CardBody+: takes several)",
        ),
        // the last tag with a syntax of its own: @host
        _ => (
            "host-syntax",
            "not a component, or several separated by |, and nothing else",
            "write @host Card, or @host Card|Dialog",
        ),
    };
    doc_error(file, doc, code, problem, fix)
}

// a component with both @slot and @content: where would the free content go?
fn slots_and_content(file: &str, doc: &DocLine) -> Diag {
    doc_error(
        file,
        doc,
        "slots-and-content",
        "a component takes slots or free content, not both",
        "keep the @slot lines or @content; free content among slots is a slot of its own: @slot body CardBody, where CardBody takes @content",
    )
}

// a component named in @slot or @host that is not written as one
fn component_name_error(file: &str, doc: &DocLine, name: &str) -> Diag {
    doc_error(
        file,
        doc,
        "invalid-name",
        &format!("\"{name}\" is not a component's name"),
        "a component's name starts with a capital letter, then letters and digits: CardHeader",
    )
}

// a variant, a flag, an attribute and a slot all become properties of the component:
// their names are well formed, and each is declared once
// taken: the names kept so far, with their lines
fn check_name(
    file: &str,
    doc: &DocLine,
    name: &str,
    hyphens: bool,
    taken: &mut Vec<(String, usize)>,
) -> Result<(), Diag> {
    if !is_name(name, hyphens) {
        let fix = if hyphens {
            "a name starts with a lowercase letter, then letters, digits and hyphens: aria-label"
        } else {
            "a name starts with a lowercase letter, then letters and digits: tone, fullWidth"
        };
        return Err(doc_error(
            file,
            doc,
            "invalid-name",
            &format!("\"{name}\" is not a name"),
            fix,
        ));
    }
    if let Some((_, line)) = taken.iter().find(|(other, _)| other == name) {
        return Err(doc_error(
            file,
            doc,
            "duplicate-name",
            &format!("{name} is already declared line {line}"),
            "rename one of them: variants, flags, attributes and slots share their names",
        ));
    }
    taken.push((name.to_string(), doc.line));
    Ok(())
}

// a line of the doc comment that starts with a tag: what it declares is added to the component
// ? after a call: if it gives an error, read_tag stops and returns that error
fn read_tag(
    file: &str,
    doc: &DocLine,
    component: &mut Component,
    taken: &mut Vec<(String, usize)>,
) -> Result<(), Diag> {
    // @variant tone info|danger - The severity. -> "@variant", "tone", "info|danger", "-", then free text
    let mut words = doc.text.split_whitespace();
    match words.next() {
        Some("@variant") => {
            let (Some(name), Some(values)) = (words.next(), words.next()) else {
                return Err(syntax_error(file, doc, "@variant"));
            };
            let text = read_doc(file, doc, words.next(), words)?;
            let (name, optional) = split_optional(name);
            check_name(file, doc, name, false, taken)?;
            component.variants.push(Variant {
                name: name.to_string(),
                optional,
                values: values.split('|').map(|value| value.to_string()).collect(),
                doc: text,
                line: doc.line,
            });
        }
        Some("@flag") => {
            let Some(name) = words.next() else {
                return Err(syntax_error(file, doc, "@flag"));
            };
            let text = read_doc(file, doc, words.next(), words)?;
            check_name(file, doc, name, false, taken)?;
            component.flags.push(Flag {
                name: name.to_string(),
                doc: text,
                line: doc.line,
            });
        }
        Some("@attr") => {
            let (Some(name), Some(kind)) = (words.next(), words.next()) else {
                return Err(syntax_error(file, doc, "@attr"));
            };
            let text = read_doc(file, doc, words.next(), words)?;
            let (name, optional) = split_optional(name);
            // an attribute keeps HTML's spelling: aria-label
            check_name(file, doc, name, true, taken)?;
            component.attrs.push(Attr {
                name: name.to_string(),
                optional,
                kind: kind.to_string(),
                doc: text,
                line: doc.line,
            });
        }
        Some("@slot") => {
            let (Some(name), Some(target)) = (words.next(), words.next()) else {
                return Err(syntax_error(file, doc, "@slot"));
            };
            if component.content != Content::None {
                return Err(slots_and_content(file, doc));
            }
            let text = read_doc(file, doc, words.next(), words)?;
            let (name, optional) = split_optional(name);
            // a + after the component: the slot takes several of them
            let (target, multiple) = match target.strip_suffix('+') {
                Some(target) => (target, true),
                None => (target, false),
            };
            if !is_component_name(target) {
                return Err(component_name_error(file, doc, target));
            }
            check_name(file, doc, name, false, taken)?;
            component.slots.push(Slot {
                name: name.to_string(),
                optional,
                component: target.to_string(),
                multiple,
                doc: text,
                line: doc.line,
            });
        }
        Some("@content") => {
            // @content text: text only; @content: anything
            let mut next = words.next();
            let mut kind = Content::Any;
            if next == Some("text") {
                kind = Content::Text;
                next = words.next();
            }
            let text = read_doc(file, doc, next, words)?;
            if !component.slots.is_empty() {
                return Err(slots_and_content(file, doc));
            }
            component.content = kind;
            component.content_doc = text;
        }
        Some("@host") => {
            // the hosts and nothing after them: @host has no text
            let (Some(names), None) = (words.next(), words.next()) else {
                return Err(syntax_error(file, doc, "@host"));
            };
            // one wrong name spoils the line: none of its hosts is kept
            if let Some(wrong) = names.split('|').find(|name| !is_component_name(name)) {
                return Err(component_name_error(file, doc, wrong));
            }
            component.hosts = names.split('|').map(|name| name.to_string()).collect();
            component.host_line = doc.line;
        }
        // the HTML of an example is not read
        Some("@example") => {}
        // any other tag is one kachi does not know
        Some(word) => {
            let list = TAGS.join(", ");
            let fix = match did_you_mean(word, &TAGS) {
                Some(tag) => format!("did you mean {tag}? the tags are {list}"),
                None => format!("use one of the tags: {list}"),
            };
            return Err(Diag::new(file, doc.line, "unknown-tag", &format!("{word}: unknown tag"), &fix));
        }
        // a line always has a word: the empty ones are not kept
        None => {}
    }
    Ok(())
}

// the selector of the component's rule: its element, its fixed attributes, then its name
// input[type="checkbox"][data-component="Checkbox"]
fn read_root(file: &str, prelude: &str, line: usize, component: &mut Component) -> Result<(), Diag> {
    let syntax_error = |problem: &str| {
        Diag::new(
            file,
            line,
            "root-syntax",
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

// the rules nested in the component's rule: each is about the component's own element
fn read_styles(file: &str, items: &[Item], component: &mut Component, diags: &mut Vec<Diag>) {
    for item in items {
        let Item::Block { prelude, line, items } = item else {
            continue;
        };
        // @media (…) { … } is no selector: only what it holds is read
        if !prelude.starts_with('@') {
            match read_styled(prelude, *line) {
                // append takes them out of the list read_styled made
                Ok(mut styled) => component.styled.append(&mut styled),
                Err(problem) => {
                    // a selector on several lines is shown on one
                    let selector = prelude.split_whitespace().collect::<Vec<&str>>().join(" ");
                    diags.push(Diag::new(
                        file,
                        *line,
                        "style-syntax",
                        &format!("{selector}: {problem}"),
                        "a nested selector is & (the component's element) and what is asked of it: &[data-tone=\"info\"], &[data-strong], &:not([data-tone]), &:hover, &::before; to style another element, give it its own component",
                    ));
                }
            }
        }
        // a rule in a rule: read the same way
        read_styles(file, items, component, diags);
    }
}

// the declarations of a block and of the blocks in it: the var() they read are kept
fn read_declarations(file: &str, items: &[Item], component: &mut Component, diags: &mut Vec<Diag>) {
    for item in items {
        match item {
            Item::Comment { .. } => {}
            Item::Block { items, .. } => read_declarations(file, items, component, diags),
            // --gap: 8px; a custom property of the component's own
            Item::Declaration { property, line, .. } if property.starts_with("--") => diags.push(Diag::new(
                file,
                *line,
                "local-property",
                &format!("{property}: a custom property declared in a component; kachi does not read them yet"),
                "use the value where it is needed; a value shared by components is a token, in tokens.css",
            )),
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
        }
    }
}

// a component's CSS is one rule, for its own element: the errors are added to diags
fn read_rules(file: &str, items: &[Item], component: &mut Component, diags: &mut Vec<Diag>) {
    let mut found = false;
    for item in items {
        match item {
            Item::Comment { .. } => {}
            Item::Declaration { property, line, .. } => diags.push(Diag::new(
                file,
                *line,
                "one-rule",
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
                read_declarations(file, items, component, diags);
                if !GLOBAL_AT_RULES.contains(&at) {
                    diags.push(Diag::new(
                        file,
                        *line,
                        "one-rule",
                        &format!("{at} beside the component's rule: only {} go there", GLOBAL_AT_RULES.join(", ")),
                        "move it inside the rule: CSS nesting reads @media (…) { … } there",
                    ));
                }
            }
            Item::Block { prelude, line, .. } if found => diags.push(Diag::new(
                file,
                *line,
                "one-rule",
                &format!("{prelude}: a second rule"),
                "nest it inside the component's rule, starting with &: &[data-tone=\"info\"] { … }, &:hover { … }; to style another element, give it its own component",
            )),
            Item::Block { prelude, line, items } => {
                found = true;
                if let Err(diag) = read_root(file, prelude, *line, component) {
                    diags.push(diag);
                }
                read_styles(file, items, component, diags);
                read_declarations(file, items, component, diags);
            }
        }
    }
    if !found {
        diags.push(Diag::new(
            file,
            1,
            "no-rule",
            &format!("{}: no rule for its element", component.name),
            &format!("write the element it renders and its name: span[data-component=\"{}\"] {{ … }}", component.name),
        ));
    }
}

// the errors found on the way are added to diags
pub fn parse_component(file: &str, src: &str, diags: &mut Vec<Diag>) -> Component {
    // components/Badge.css -> Badge
    let name = file.trim_start_matches("components/").trim_end_matches(".css");
    // starts empty: each line of the doc comment adds to it
    let mut component = Component {
        name: name.to_string(),
        file: file.to_string(),
        element: String::new(),
        fixed: Vec::new(),
        description: String::new(),
        variants: Vec::new(),
        flags: Vec::new(),
        attrs: Vec::new(),
        slots: Vec::new(),
        content: Content::None,
        content_doc: String::new(),
        hosts: Vec::new(),
        host_line: 0,
        styled: Vec::new(),
        vars: Vec::new(),
        registered: Vec::new(),
    };
    let mut description: Vec<String> = Vec::new();
    // the description stops at the first tag
    let mut in_description = true;
    let mut taken = Vec::new();
    // a file whose CSS is not well formed gives that error and nothing else
    let items = match read_css(file, src) {
        Ok(items) => items,
        Err(diag) => {
            diags.push(diag);
            return component;
        }
    };
    // the doc comment is the first /** … */ of the file, outside its rules
    let lines = items
        .iter()
        .find_map(|item| match item {
            Item::Comment { text, line } => doc_lines(text, *line),
            _ => None,
        })
        .unwrap_or_default();
    for doc in lines {
        if doc.text.starts_with('@') {
            in_description = false;
            // one error at most per line: the line is then left out
            if let Err(diag) = read_tag(file, &doc, &mut component, &mut taken) {
                diags.push(diag);
            }
        } else if in_description {
            // text after the first tag is the HTML under @example: not read
            description.push(doc.text);
        }
    }
    component.description = description.join(" ");
    read_rules(file, &items, &mut component, diags);
    component
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn reads_variants_and_flags() {
        let src = "/**\n * A card.\n *\n * @variant tone info|danger - The severity.\n * @variant size? sm|lg\n * @flag strong - Draws the eye.\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes.len(), 0);
        assert_eq!(component.name, "Card");
        assert_eq!(component.variants.len(), 2);
        assert_eq!(component.variants[0].name, "tone");
        assert_eq!(component.variants[0].optional, false);
        assert_eq!(component.variants[0].values, ["info", "danger"]);
        assert_eq!(component.variants[0].line, 4);
        assert_eq!(component.variants[1].name, "size");
        assert_eq!(component.variants[1].optional, true);
        assert_eq!(component.flags.len(), 1);
        assert_eq!(component.flags[0].name, "strong");
        assert_eq!(component.flags[0].line, 6);
    }

    #[test]
    fn reads_attrs() {
        let (component, codes) = parse("/**\n * @attr value string - The text.\n * @attr aria-label? string\n * @attr loading? lazy|eager\n */\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.attrs.len(), 3);
        assert_eq!(component.attrs[0].name, "value");
        assert_eq!(component.attrs[0].optional, false);
        assert_eq!(component.attrs[0].kind, "string");
        assert_eq!(component.attrs[1].name, "aria-label");
        assert_eq!(component.attrs[2].optional, true);
        assert_eq!(component.attrs[2].kind, "lazy|eager");
    }

    #[test]
    fn reads_slots_in_order() {
        let src = "/**\n * @slot header? CardHeader - The title.\n * @slot bodies CardBody+\n * @slot items? ListItem+\n * @slot legend Legend\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes.len(), 0);
        let slots = &component.slots;
        assert_eq!(slots.len(), 4);
        assert_eq!(slots[0].name, "header");
        assert_eq!(slots[0].component, "CardHeader");
        // optional or not, one or several: the four cases
        assert_eq!((slots[0].optional, slots[0].multiple), (true, false));
        assert_eq!((slots[1].optional, slots[1].multiple), (false, true));
        assert_eq!((slots[2].optional, slots[2].multiple), (true, true));
        assert_eq!((slots[3].optional, slots[3].multiple), (false, false));
        assert_eq!(slots[2].component, "ListItem");
        assert_eq!(slots[3].line, 5);
    }

    #[test]
    fn reads_the_kind_of_content() {
        assert_eq!(parse("/**\n * A picture.\n */\n").0.content, Content::None);
        assert_eq!(parse("/**\n * @content\n */\n").0.content, Content::Any);
        assert_eq!(parse("/**\n * @content text\n */\n").0.content, Content::Text);
    }

    #[test]
    fn reads_hosts() {
        let (component, codes) = parse("/**\n * A body.\n * @host Card|Dialog\n */\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.hosts, ["Card", "Dialog"]);
        assert_eq!(component.host_line, 3);
    }

    #[test]
    fn keeps_the_description_and_the_text_after_a_tag() {
        let src = "/**\n * A card: a framed block.\n *\n * For one subject.\n * @variant tone info|danger - The   severity.\n * @flag strong - Draws the eye.\n * @attr id? string - Its anchor.\n * @slot header? CardHeader - The title.\n * @example\n *   <section data-component=\"Card\"></section>\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes.len(), 0);
        assert_eq!(component.description, "A card: a framed block. For one subject.");
        assert_eq!(component.variants[0].doc, "The severity.");
        assert_eq!(component.flags[0].doc, "Draws the eye.");
        assert_eq!(component.attrs[0].doc, "Its anchor.");
        assert_eq!(component.slots[0].doc, "The title.");
        assert_eq!(parse("/**\n * @flag strong\n */\n").0.flags[0].doc, "");
    }

    #[test]
    fn reports_lines_kachi_cannot_read() {
        let src = "/**\n * @variant tone\n * @flag\n * @attr value\n * @slot header\n * @host\n * @host Card Dialog\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(
            codes,
            [
                "variant-syntax",
                "flag-syntax",
                "attr-syntax",
                "slot-syntax",
                "host-syntax",
                "host-syntax"
            ]
        );
        assert_eq!(component.slots.len(), 0);
        assert_eq!(component.content, Content::None);
        assert_eq!(component.hosts.len(), 0);
    }

    #[test]
    fn reads_the_text_about_content() {
        let (component, codes) = parse("/**\n * @content text - The label.\n */\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.content, Content::Text);
        assert_eq!(component.content_doc, "The label.");
        let (component, _) = parse("/**\n * @content - Whatever the card shows.\n */\n");
        assert_eq!(component.content, Content::Any);
        assert_eq!(component.content_doc, "Whatever the card shows.");
    }

    #[test]
    fn reports_text_without_a_hyphen() {
        let src = "/**\n * @variant tone info | danger\n * @flag strong Draws the eye.\n * @attr value string number\n * @slot header CardHeader CardBody\n * @content The content.\n * @flag wide -\n */\nsection[data-component=\"Card\"] {\n}\n";
        let mut diags = Vec::new();
        let component = parse_component("components/Card.css", src, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["doc-syntax"; 6]);
        assert_eq!(
            diags[0].message,
            "@variant tone info | danger: \"|\" after the declaration, without a hyphen"
        );
        assert_eq!(diags[5].message, "@flag wide -: no text after the hyphen");
        assert_eq!(component.variants.len(), 0);
        assert_eq!(component.content, Content::None);
    }

    #[test]
    fn reports_names_that_are_not_names() {
        let src = "/**\n * @variant Tone info|danger\n * @flag 2x\n * @attr aria_label string\n * @slot header: CardHeader\n * @slot footer cardFooter\n * @slot items ListItem*\n * @host Card|dialog\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes, ["invalid-name"; 7]);
        assert_eq!(component.variants.len(), 0);
        assert_eq!(component.flags.len(), 0);
        assert_eq!(component.attrs.len(), 0);
        assert_eq!(component.slots.len(), 0);
        assert_eq!(component.hosts.len(), 0);
    }

    #[test]
    fn reports_a_name_declared_twice() {
        let src = "/**\n * @variant size sm|lg\n * @attr size number\n * @slot size CardHeader\n * @flag size\n * @flag strong\n */\nsection[data-component=\"Card\"] {\n}\n";
        let mut diags = Vec::new();
        let component = parse_component("components/Card.css", src, &mut diags);
        assert_eq!(diags.len(), 3);
        assert_eq!(diags[0].code, "duplicate-name");
        assert_eq!(diags[0].line, 3);
        assert_eq!(diags[0].message, "@attr size number: size is already declared line 2");
        // the first one is kept
        assert_eq!(component.variants.len(), 1);
        assert_eq!(component.attrs.len(), 0);
        assert_eq!(component.flags.len(), 1);
    }

    #[test]
    fn reports_slots_with_content() {
        let (component, codes) = parse("/**\n * @slot header CardHeader\n * @content\n */\n");
        assert_eq!(codes, ["slots-and-content"]);
        assert_eq!(component.slots.len(), 1);
        let (component, codes) = parse("/**\n * @content\n * @slot header CardHeader\n */\n");
        assert_eq!(codes, ["slots-and-content"]);
        assert_eq!(component.content, Content::Any);
    }

    #[test]
    fn reports_an_unknown_tag() {
        let src = "/**\n * A badge.\n * @varient tone info|danger\n * @something\n */\nspan[data-component=\"Badge\"] {\n}\n";
        let mut diags = Vec::new();
        parse_component("components/Badge.css", src, &mut diags);
        assert_eq!(diags.len(), 2);
        assert_eq!(diags[0].code, "unknown-tag");
        assert_eq!(diags[0].file, "components/Badge.css");
        assert_eq!(diags[0].line, 3);
        assert_eq!(diags[0].message, "@varient: unknown tag");
        assert!(diags[0].fix.starts_with("did you mean @variant?"));
        assert!(diags[1].fix.starts_with("use one of the tags"));
    }

    #[test]
    fn does_not_read_an_example_as_tags() {
        let src = "/**\n * @flag strong\n * @example\n *   <span data-component=\"Badge\">@flag fake</span>\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes.len(), 0);
        assert_eq!(component.flags.len(), 1);
        assert_eq!(component.description, "");
    }

    #[test]
    fn reads_the_first_doc_comment_outside_the_rules() {
        let (component, codes) = parse("/* a plain comment */\n\n/**\n * A card.\n * @flag strong\n */\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.description, "A card.");
        assert_eq!(component.flags.len(), 1);
        // a /** inside a string or inside a rule is not the file's doc comment
        let (component, codes) = parse_file("section[data-component=\"Card\"] {\n  content: \"/** @flag fake */\";\n  /** @flag inner */\n}\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.flags.len(), 0);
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
        assert_eq!(parse_file("/**\n * A card.\n */\n").1, ["no-rule"]);
        assert_eq!(parse("").1.len(), 0);
        assert_eq!(parse("section[data-component=\"Card\"] {\n}\n").1, ["one-rule"]);
        assert_eq!(parse_file("h2 {\n}\n").1, ["root-syntax"]);
        assert_eq!(parse("color: red;\n").1, ["one-rule"]);
        assert_eq!(parse("@media (width < 600px) {\n}\n").1, ["one-rule"]);
        // a file that is not well formed gives that error alone
        assert_eq!(parse_file("section[data-component=\"Card\"] {\n").1, ["css-syntax"]);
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
            assert_eq!(rule(selector), ["root-syntax"], "{selector}");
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
        assert_eq!(codes, ["style-syntax"; 3]);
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
