use serde::Serialize;

use crate::css::{Item, Styled, read_css};
use crate::diag::Diag;
use crate::doc::{DocLine, doc_lines};
use crate::rule::read_rules;
use crate::suggest::did_you_mean;

// the tags a doc comment can use
const TAGS: [&str; 10] = [
    "@variant", "@flag", "@attr", "@fixed", "@value", "@event", "@slot", "@content", "@host", "@example",
];

// a name as CSS and HTML write it, after a prefix: fullWidth -> data-full-width
fn hyphenated(prefix: &str, name: &str) -> String {
    let mut out = String::from(prefix);
    for letter in name.chars() {
        if letter.is_ascii_uppercase() {
            out.push('-');
        }
        out.push(letter.to_ascii_lowercase());
    }
    out
}

// fullWidth -> data-full-width: the attribute a variant or a flag is written as
fn attribute_of(name: &str) -> String {
    hyphenated("data-", name)
}

// a variant from the doc comment: @variant tone info|danger
#[derive(Debug, Serialize)]
pub struct Variant {
    pub name: String,
    // the attribute it is written as, in the CSS and in the HTML: data-tone
    pub attribute: String,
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
    // the attribute it is written as: data-full-width for fullWidth
    pub attribute: String,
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

// a free value given to each instance, through a custom property: @value progress number
#[derive(Debug, Serialize)]
pub struct Value {
    pub name: String,
    // the custom property it is written as, on the element: --progress
    pub property: String,
    // @value progress? number: without it, the property keeps its initial-value
    pub optional: bool,
    // number, the only type for now ("type" in JSON, as for an attribute)
    #[serde(rename = "type")]
    pub kind: String,
    pub doc: String,
    pub line: usize,
}

// an event of its element that a view can listen to: @event click
#[derive(Debug, Serialize)]
pub struct Event {
    // its name in the DOM: click, keydown
    pub name: String,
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

// an attribute every instance has, with that value: @fixed type="checkbox"
// the view does not choose it: it is no property of the component
#[derive(Debug, PartialEq, Serialize)]
pub struct Fixed {
    pub name: String,
    pub value: String,
    pub line: usize,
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
    // @fixed type="checkbox": what every instance has
    pub fixed: Vec<Fixed>,
    // the text before the first tag
    pub description: String,
    pub variants: Vec<Variant>,
    pub flags: Vec<Flag>,
    pub attrs: Vec<Attr>,
    pub values: Vec<Value>,
    pub events: Vec<Event>,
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
    // the line of @content, for the errors about it: not in the JSON
    #[serde(skip)]
    pub content_line: usize,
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
pub fn is_component_name(word: &str) -> bool {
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
                return Err(doc_error(file, doc, "tag-syntax", "no text after the hyphen", fix));
            }
            Ok(text)
        }
        // without the hyphen, a word too many would pass for text: @variant tone info | danger
        Some(word) => Err(doc_error(
            file,
            doc,
            "tag-syntax",
            &format!("\"{word}\" after the declaration, without a hyphen"),
            fix,
        )),
    }
}

// a tag's line that kachi cannot read: what is wrong, and how to write it
fn syntax_error(file: &str, doc: &DocLine, tag: &str) -> Diag {
    let (problem, fix) = match tag {
        "@variant" => (
            "not a name and its values",
            "write @variant tone info|danger (the values separated by |; @variant size? sm|lg: optional)",
        ),
        "@flag" => ("no name", "write @flag strong"),
        "@attr" => (
            "not a name and its type",
            "write @attr value string (@attr placeholder? string: optional)",
        ),
        "@fixed" => (
            "not an attribute and its value, and nothing else",
            "write @fixed type=\"checkbox\": the attribute, =, then its value in double quotes",
        ),
        "@value" => (
            "not a name and the type number",
            "write @value progress number (@value progress? number: optional); number is the only type for now",
        ),
        "@event" => ("no name", "write @event click"),
        "@slot" => (
            "not a name and its component",
            "write @slot header CardHeader (@slot header? CardHeader: can be left empty; @slot bodies CardBody+: takes several)",
        ),
        // the last tag with a syntax of its own: @host
        _ => (
            "not a component, or several separated by |, and nothing else",
            "write @host Card, or @host Card|Dialog",
        ),
    };
    doc_error(file, doc, "tag-syntax", problem, fix)
}

// what is wrong with a list of values written a|b|c: an empty one, or one written twice
fn values_problem(list: &str) -> Option<String> {
    let values: Vec<&str> = list.split('|').collect();
    for (index, value) in values.iter().enumerate() {
        if value.is_empty() {
            return Some(format!("an empty value in {list}"));
        }
        // the same value earlier in the list
        if values[..index].contains(value) {
            return Some(format!("{value} is written twice in {list}"));
        }
    }
    None
}

// style holds the @value lines, and nothing else: a view styles through variants, flags and values
const STYLE_KEPT: &str = "style is kept for the @value lines";
const STYLE_FIX: &str = "use a @variant, a @flag or a @value: @value progress number is written style=\"--progress: 40\"";

// the types an @attr can have, besides a set of values
const ATTR_TYPES: [&str; 3] = ["string", "number", "boolean"];

// the type of an @attr: one of ATTR_TYPES, or a set of values: lazy|eager
fn check_attr_type(file: &str, doc: &DocLine, kind: &str) -> Result<(), Diag> {
    if ATTR_TYPES.contains(&kind) {
        return Ok(());
    }
    let types = "the type is string, number, boolean, or a set of values: @attr loading? lazy|eager";
    // one word that is not a type: a typo, or a set of a single value
    if !kind.contains('|') {
        let fix = match did_you_mean(kind, &ATTR_TYPES) {
            Some(near) => format!("did you mean {near}? {types}"),
            None => types.to_string(),
        };
        return Err(doc_error(file, doc, "tag-syntax", &format!("{kind} is not a type"), &fix));
    }
    if let Some(problem) = values_problem(kind) {
        let fix = "write each value once, separated by |: @attr loading? lazy|eager";
        return Err(doc_error(file, doc, "tag-syntax", &problem, fix));
    }
    Ok(())
}

// type="checkbox" -> ("type", "checkbox"): an attribute, =, then its value in double quotes
fn read_fixed(text: &str) -> Option<(&str, &str)> {
    let (name, quoted) = text.split_once('=')?;
    let value = quoted.strip_prefix('"')?.strip_suffix('"')?;
    // a quote inside the value would end it in HTML
    if value.contains('"') {
        return None;
    }
    Some((name, value))
}

// a tag a component has once at most, already read on an earlier line
fn written_twice(file: &str, doc: &DocLine, tag: &str, first: usize, fix: &str) -> Diag {
    doc_error(file, doc, "duplicate", &format!("{tag} is already written line {first}"), fix)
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
            "duplicate",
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
            if let Some(problem) = values_problem(values) {
                let fix = "write each value once, separated by |: @variant tone info|danger";
                return Err(doc_error(file, doc, "tag-syntax", &problem, fix));
            }
            let (name, optional) = split_optional(name);
            check_name(file, doc, name, false, taken)?;
            component.variants.push(Variant {
                name: name.to_string(),
                attribute: attribute_of(name),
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
                attribute: attribute_of(name),
                doc: text,
                line: doc.line,
            });
        }
        Some("@attr") => {
            let (Some(name), Some(kind)) = (words.next(), words.next()) else {
                return Err(syntax_error(file, doc, "@attr"));
            };
            let text = read_doc(file, doc, words.next(), words)?;
            check_attr_type(file, doc, kind)?;
            let (name, optional) = split_optional(name);
            if name == "style" {
                return Err(doc_error(file, doc, "tag-syntax", STYLE_KEPT, STYLE_FIX));
            }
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
        Some("@fixed") => {
            // the line is not cut into words here: a value can hold spaces
            let rest = doc.text["@fixed".len()..].trim();
            let Some((name, value)) = read_fixed(rest) else {
                return Err(syntax_error(file, doc, "@fixed"));
            };
            if name == "style" {
                return Err(doc_error(file, doc, "tag-syntax", STYLE_KEPT, STYLE_FIX));
            }
            // data-* is where variants and flags go: the view chooses them
            if name.starts_with("data-") {
                return Err(doc_error(
                    file,
                    doc,
                    "tag-syntax",
                    &format!("{name} is fixed, and a data-* attribute is a variant or a flag"),
                    "remove the line: what every instance has is styled in the rule itself, what the view chooses is a @variant or a @flag",
                ));
            }
            if !is_name(name, true) {
                return Err(doc_error(
                    file,
                    doc,
                    "invalid-name",
                    &format!("\"{name}\" is not an attribute's name"),
                    "an attribute is named as HTML names it, in lowercase: type, aria-live",
                ));
            }
            // a fixed attribute is no property: its name is not one of taken
            if let Some(fixed) = component.fixed.iter().find(|fixed| fixed.name == name) {
                return Err(doc_error(
                    file,
                    doc,
                    "duplicate",
                    &format!("{name} is already fixed line {}", fixed.line),
                    "remove one of the two lines",
                ));
            }
            component.fixed.push(Fixed {
                name: name.to_string(),
                value: value.to_string(),
                line: doc.line,
            });
        }
        Some("@value") => {
            // number is the only type kachi reads for now
            let (Some(name), Some("number")) = (words.next(), words.next()) else {
                return Err(syntax_error(file, doc, "@value"));
            };
            let text = read_doc(file, doc, words.next(), words)?;
            let (name, optional) = split_optional(name);
            check_name(file, doc, name, false, taken)?;
            component.values.push(Value {
                name: name.to_string(),
                property: hyphenated("--", name),
                optional,
                kind: "number".to_string(),
                doc: text,
                line: doc.line,
            });
        }
        Some("@event") => {
            let Some(name) = words.next() else {
                return Err(syntax_error(file, doc, "@event"));
            };
            let text = read_doc(file, doc, words.next(), words)?;
            // kachi keeps no list of the events that exist: a reader knows the ones it can write
            if name.is_empty() || !name.chars().all(|letter| letter.is_ascii_lowercase()) {
                return Err(doc_error(
                    file,
                    doc,
                    "invalid-name",
                    &format!("\"{name}\" is not an event's name"),
                    "an event is named as the DOM names it, in lowercase letters: click, keydown",
                ));
            }
            // events have names of their own: a variant can be called change too
            if let Some(event) = component.events.iter().find(|event| event.name == name) {
                return Err(doc_error(
                    file,
                    doc,
                    "duplicate",
                    &format!("{name} is already declared line {}", event.line),
                    "remove one of the two lines",
                ));
            }
            component.events.push(Event {
                name: name.to_string(),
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
            if component.content_line != 0 {
                return Err(written_twice(file, doc, "@content", component.content_line, "keep one @content line"));
            }
            if !component.slots.is_empty() {
                return Err(slots_and_content(file, doc));
            }
            component.content = kind;
            component.content_doc = text;
            component.content_line = doc.line;
        }
        Some("@host") => {
            // the hosts and nothing after them: @host has no text
            let (Some(names), None) = (words.next(), words.next()) else {
                return Err(syntax_error(file, doc, "@host"));
            };
            if component.host_line != 0 {
                return Err(written_twice(file, doc, "@host", component.host_line, "write one line, the hosts separated by |: @host Card|Dialog"));
            }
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
        values: Vec::new(),
        events: Vec::new(),
        slots: Vec::new(),
        content: Content::None,
        content_doc: String::new(),
        hosts: Vec::new(),
        host_line: 0,
        content_line: 0,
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
    // once every line is read: @attr can be written before @fixed, or after
    for attr in &component.attrs {
        if let Some(fixed) = component.fixed.iter().find(|fixed| fixed.name == attr.name) {
            diags.push(Diag::new(
                file,
                attr.line,
                "duplicate",
                &format!("@attr {}: also fixed line {}, @fixed {}=\"{}\"", attr.name, fixed.line, fixed.name, fixed.value),
                "remove one of the two lines: an attribute every instance has is not given by the view; another value is another component",
            ));
        }
    }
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
    fn writes_a_name_as_an_attribute() {
        assert_eq!(attribute_of("tone"), "data-tone");
        assert_eq!(attribute_of("fullWidth"), "data-full-width");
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
    fn reports_values_empty_or_written_twice() {
        let src = "/**\n * @variant tone info||danger\n * @variant size sm|lg|sm\n * @attr loading lazy|\n * @attr mode on|off|on\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes, ["tag-syntax"; 4]);
        assert_eq!(component.variants.len(), 0);
        assert_eq!(component.attrs.len(), 0);
    }

    #[test]
    fn reports_an_attr_type_kachi_does_not_know() {
        let mut diags = Vec::new();
        parse_component("components/Card.css", "/**\n * @attr key strnig\n * @attr mode eager\n */\nsection[data-component=\"Card\"] {\n}\n", &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["tag-syntax"; 2]);
        assert_eq!(diags[0].message, "@attr key strnig: strnig is not a type");
        assert!(diags[0].fix.starts_with("did you mean string? "));
        // a set of a single value is no set
        assert!(!diags[1].fix.starts_with("did you mean"));
    }

    #[test]
    fn refuses_an_attr_style() {
        assert_eq!(parse("/**\n * @attr style string\n * @attr style? string\n */\n").1, ["tag-syntax"; 2]);
    }

    #[test]
    fn reads_fixed_attributes() {
        // a value can hold spaces, or nothing
        let (component, codes) = parse("/**\n * @fixed role=\"tab\"\n * @fixed aria-label=\"Close the dialog\"\n * @fixed alt=\"\"\n */\n");
        assert_eq!(codes.len(), 0);
        let fixed = |name: &str, value: &str, line: usize| Fixed { name: name.to_string(), value: value.to_string(), line };
        assert_eq!(
            component.fixed,
            [fixed("role", "tab", 2), fixed("aria-label", "Close the dialog", 3), fixed("alt", "", 4)]
        );
    }

    #[test]
    fn reports_a_fixed_line_kachi_cannot_read() {
        let line = |text: &str| parse(&format!("/**\n * {text}\n */\n")).1;
        // no value, no quotes, the wrong quotes, a quote in the value, text after it
        for text in [
            "@fixed",
            "@fixed multiple",
            "@fixed type=checkbox",
            "@fixed type='checkbox'",
            "@fixed title=\"a \"b\" c\"",
            "@fixed type=\"checkbox\" - A checkbox.",
        ] {
            assert_eq!(line(text), ["tag-syntax"], "{text}");
        }
        // style is kept for the values, data-* for the variants and the flags
        assert_eq!(line("@fixed style=\"color: red\""), ["tag-syntax"]);
        assert_eq!(line("@fixed data-tone=\"info\""), ["tag-syntax"]);
        assert_eq!(line("@fixed Type=\"checkbox\""), ["invalid-name"]);
    }

    #[test]
    fn reports_an_attribute_fixed_twice_or_also_given() {
        let (component, codes) = parse("/**\n * @fixed type=\"text\"\n * @fixed type=\"email\"\n */\n");
        assert_eq!(codes, ["duplicate"]);
        // the first one is kept
        assert_eq!(component.fixed[0].value, "text");
        // @attr before @fixed or after: the error is on the @attr line
        let src = "/**\n * @attr type string\n * @fixed type=\"text\"\n * @fixed role=\"tab\"\n * @attr role string\n */\nsection[data-component=\"Card\"] {\n}\n";
        let mut diags = Vec::new();
        parse_component("components/Card.css", src, &mut diags);
        let found: Vec<(&str, usize)> = diags.iter().map(|diag| (diag.code, diag.line)).collect();
        assert_eq!(found, [("duplicate", 2), ("duplicate", 5)]);
        assert_eq!(diags[0].message, "@attr type: also fixed line 3, @fixed type=\"text\"");
        // a fixed attribute is no property: a variant can have its name
        let src = "/**\n * @fixed type=\"button\"\n * @variant type primary|plain\n */\nsection[data-component=\"Card\"] {\n  &[data-type=\"primary\"], &[data-type=\"plain\"] { gap: 0; }\n}\n";
        assert_eq!(parse_file(src).1.len(), 0);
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
        assert_eq!(codes, ["tag-syntax"; 6]);
        assert_eq!(component.slots.len(), 0);
        assert_eq!(component.content, Content::None);
        assert_eq!(component.hosts.len(), 0);
    }

    #[test]
    fn reports_host_and_content_written_twice() {
        let mut diags = Vec::new();
        let src = "/**\n * @host Card\n * @content\n * @host Dialog\n * @content text\n */\nh2[data-component=\"CardHeader\"] {\n}\n";
        let component = parse_component("components/CardHeader.css", src, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["duplicate"; 2]);
        assert_eq!(diags[0].message, "@host Dialog: @host is already written line 2");
        assert_eq!(diags[1].line, 5);
        // the first lines are the ones kept
        assert_eq!(component.hosts, ["Card"]);
        assert_eq!(component.content, Content::Any);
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
        assert_eq!(codes, ["tag-syntax"; 6]);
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
        assert_eq!(diags[0].code, "duplicate");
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
    fn reads_values() {
        let (component, codes) = parse("/**\n * @value progress number - How far.\n * @value maxWidth? number\n * @value size length\n * @value\n */\n");
        assert_eq!(codes, ["tag-syntax"; 2]);
        assert_eq!(component.values.len(), 2);
        assert_eq!(component.values[0].name, "progress");
        assert_eq!(component.values[0].property, "--progress");
        assert_eq!(component.values[0].doc, "How far.");
        assert!(!component.values[0].optional);
        assert_eq!(component.values[1].property, "--max-width");
        assert!(component.values[1].optional);
    }

    #[test]
    fn reads_events() {
        let (component, codes) = parse("/**\n * @event click - When pressed.\n * @event keydown\n */\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.events.len(), 2);
        assert_eq!(component.events[0].name, "click");
        assert_eq!(component.events[0].doc, "When pressed.");
        assert_eq!(component.events[1].line, 3);
    }

    #[test]
    fn refuses_an_event_badly_named_or_declared_twice() {
        let src = "/**\n * @event\n * @event onClick\n * @event key-down\n * @event click\n * @event click\n * @variant click a|b\n */\nsection[data-component=\"Card\"] {\n  &[data-click=\"a\"], &[data-click=\"b\"] { gap: 0; }\n}\n";
        let mut diags = Vec::new();
        let component = parse_component("components/Card.css", src, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["tag-syntax", "invalid-name", "invalid-name", "duplicate"]);
        assert_eq!(diags[1].message, "@event onClick: \"onClick\" is not an event's name");
        assert_eq!(diags[3].message, "@event click: click is already declared line 5");
        // a variant with the name of an event is not a duplicate
        assert_eq!(component.events.len(), 1);
        assert_eq!(component.variants.len(), 1);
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
}
