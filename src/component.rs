use serde::Serialize;

use crate::css::{Item, Styled, read_css};
use crate::diag::Diag;
use crate::doc::{DocLine, doc_lines};
use crate::rule::read_rules;
use crate::suggest::did_you_mean;

// the tags a doc comment can use
const TAGS: [&str; 4] = ["@attr", "@var", "@slot", "@content"];

// an attribute from the doc comment, named as the HTML writes it:
// @attr data-tone info|danger, @attr data-strong boolean, @attr href? string
#[derive(Debug, Serialize)]
pub struct Attr {
    pub name: String,
    // @attr placeholder? string: the attribute can be left out; a boolean always can
    pub optional: bool,
    // its type as written: string, number, boolean, or a set of values (lazy|eager)
    // (type is a reserved word in Rust: the field is kind here, "type" in JSON)
    #[serde(rename = "type")]
    pub kind: String,
    // the text after the hyphen: @attr data-tone info|danger - The severity.
    pub doc: String,
    // in the component's file, from 1
    pub line: usize,
}

impl Attr {
    // data-tone, data-strong: the component's own attributes, there for the style
    pub fn is_data(&self) -> bool {
        self.name.starts_with("data-")
    }

    // the values of a set: info, danger; none for string, number and boolean
    pub fn values(&self) -> Vec<&str> {
        if ATTR_TYPES.contains(&self.kind.as_str()) {
            return Vec::new();
        }
        self.kind.split('|').collect()
    }
}

// a free value given to each instance, through a custom property: @var --progress number
#[derive(Debug, Serialize)]
pub struct Var {
    // the custom property, as the CSS reads it and as the element holds it: --progress
    pub name: String,
    // @var --progress? number: without it, the property keeps its initial-value
    pub optional: bool,
    // number, the only type for now ("type" in JSON, as for an attribute)
    #[serde(rename = "type")]
    pub kind: String,
    pub doc: String,
    pub line: usize,
}

// the place of a part in its host: & > h2[data-slot="header"]
#[derive(Debug, Serialize)]
pub struct Place {
    // the name the selector gives the place: header
    pub name: String,
    // what @slot says in the part's comment: how many of the part the place takes
    pub arity: Arity,
    // the line of the part's selector
    pub line: usize,
}

// a place of a component and the part that fills it
#[derive(Serialize)]
pub struct Slot {
    // in JSON, its fields are the slot's own: name, optional, multiple, line
    #[serde(flatten)]
    pub place: Place,
    // the part: a component nested in the rule of its host, with all a component has
    pub component: Component,
}

// how many of its part a place takes
// in JSON: "one", "optional", "multiple"
#[derive(Debug, PartialEq, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Arity {
    // @slot one: exactly one
    One,
    // @slot optional: one, or none
    Optional,
    // @slot multiple: a list, that can be empty
    Multiple,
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
    // None for select[multiple]: the attribute is there, with no value; null in JSON
    pub value: Option<String>,
}

// a custom property read by a declaration: padding: var(--space-sm)
#[derive(Debug, PartialEq)]
pub struct Read {
    // padding
    pub property: String,
    // --space-sm
    pub name: String,
    pub line: usize,
}

// what a file declares for the whole page, beside its rule: @keyframes pulse, @property --progress
#[derive(Debug, PartialEq)]
pub struct Global {
    // @keyframes or @property
    pub rule: String,
    // pulse, --progress
    pub name: String,
    pub line: usize,
}

// what kachi understood of a component's file
#[derive(Serialize)]
pub struct Component {
    // badge; a part has no name, only the slot it fills: nothing is written in the JSON
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    // how the errors call it: badge, and for a part what the file writes, header of card; not in the JSON
    #[serde(skip)]
    pub label: String,
    // its name in the design system: components/badge.css
    pub file: String,
    // the HTML element it renders: span
    pub element: String,
    // input[type="checkbox"][data-component="checkbox"]: type is fixed
    pub fixed: Vec<Fixed>,
    // the text before the first tag
    pub description: String,
    pub attrs: Vec<Attr>,
    // @var --progress number: in the JSON, vars
    pub vars: Vec<Var>,
    // its parts, in the order they are written in its rule: the order they are rendered
    pub slots: Vec<Slot>,
    pub content: Content,
    // the text after the hyphen: @content text - The label.
    #[serde(rename = "contentDoc")]
    pub content_doc: String,
    // the line of @content, for the errors about it: not in the JSON
    #[serde(skip)]
    pub content_line: usize,
    // the attributes the CSS styles, checked against the doc comment: not in the JSON
    #[serde(skip)]
    pub styled: Vec<Styled>,
    // the var() of its declarations, checked against tokens.css: not in the JSON
    #[serde(skip)]
    pub reads: Vec<Read>,
    // @property --progress beside the rule: a custom property of its own, not a token
    #[serde(skip)]
    pub registered: Vec<String>,
    // the names it declares for the whole page, each declared once: not in the JSON
    #[serde(skip)]
    pub globals: Vec<Global>,
    // @slot one, @slot optional, @slot multiple: what a part's comment says of its place, kept until the slot is made
    // the line of @slot, 0 without one
    #[serde(skip)]
    pub slot_line: usize,
    #[serde(skip)]
    pub slot_arity: Arity,
}

impl Component {
    // a component with a name and nothing else: its comment and its rule add to it
    pub fn new(name: &str, file: &str) -> Component {
        Component {
            name: name.to_string(),
            label: name.to_string(),
            file: file.to_string(),
            element: String::new(),
            fixed: Vec::new(),
            description: String::new(),
            attrs: Vec::new(),
            vars: Vec::new(),
            slots: Vec::new(),
            content: Content::None,
            content_doc: String::new(),
            content_line: 0,
            styled: Vec::new(),
            reads: Vec::new(),
            registered: Vec::new(),
            globals: Vec::new(),
            slot_line: 0,
            slot_arity: Arity::One,
        }
    }

    // the text about what a tag declared last: the lines under the tag are added to it
    // None for @slot, which takes no text
    fn text_of(&mut self, tag: &str) -> Option<&mut String> {
        match tag {
            "@attr" => self.attrs.last_mut().map(|attr| &mut attr.doc),
            "@var" => self.vars.last_mut().map(|var| &mut var.doc),
            "@content" => Some(&mut self.content_doc),
            _ => None,
        }
    }
}

// size? -> ("size", true): a ? after a name makes it optional
fn split_optional(name: &str) -> (&str, bool) {
    match name.strip_suffix('?') {
        Some(name) => (name, true),
        None => (name, false),
    }
}

// data-tone, aria-label, max-width, date-picker: what an attribute, a var, a place or a component can be called,
// as HTML writes it: lowercase letters and digits, in words joined by hyphens
// capitals: an attribute of the browser keeps its spelling, and SVG has some: viewBox
pub fn is_name(word: &str, capitals: bool) -> bool {
    let letter = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit() || (capitals && letter.is_ascii_uppercase());
    // it starts with a letter, and no word is empty: not 2x, -tone, tone-, full--width
    word.starts_with(|first: char| first.is_ascii_lowercase())
        && word.split('-').all(|part| !part.is_empty() && part.chars().all(letter))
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
    let fix = "text about a tag goes after a hyphen: @attr data-strong boolean - Draws the eye.";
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
        // without the hyphen, a word too many would pass for text: @attr data-tone info | danger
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
        "@attr" => (
            "not a name and its type",
            "write @attr data-tone info|danger, @attr data-strong boolean or @attr href string (@attr href? string: optional)",
        ),
        // the other tag with a name and a type: @var
        _ => (
            "not a name and the type number",
            "write @var --progress number (@var --progress? number: optional); number is the only type for now",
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

// style holds the @var lines, and nothing else: a view styles through data-* attributes and vars
// how many of a part its slot takes: the three words of @slot
pub const SLOT_FIX: &str = "write @slot one (the slot takes exactly one), @slot optional (it can be left empty) or @slot multiple (it takes a list, that can be empty)";
pub const STYLE_KEPT: &str = "style is kept for the @var lines";
pub const STYLE_FIX: &str = "use a data-* attribute or a @var: @var --progress number is written style=\"--progress: 40\"";

// the types an @attr can have, besides a set of values
const ATTR_TYPES: [&str; 3] = ["string", "number", "boolean"];

// the type of an @attr: one of ATTR_TYPES, or a set of values: lazy|eager
fn check_attr_type(file: &str, doc: &DocLine, kind: &str) -> Result<(), Diag> {
    if ATTR_TYPES.contains(&kind) {
        return Ok(());
    }
    let types = "the type is string, number, boolean, or a set of values: @attr data-tone info|danger; with one value, it is there or not: boolean";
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

// a tag a component has once at most, already read on an earlier line
fn written_twice(file: &str, doc: &DocLine, tag: &str, first: usize, fix: &str) -> Diag {
    doc_error(file, doc, "duplicate", &format!("{tag} is already written line {first}"), fix)
}

// the name of an attribute or of a var is well formed, and declared once
// attribute: an attribute of the browser keeps its capitals
// first: the line of an earlier declaration of the same attribute, or of the same var
fn check_name(file: &str, doc: &DocLine, name: &str, attribute: bool, first: Option<usize>) -> Result<(), Diag> {
    let named = if attribute {
        // viewBox is the browser's spelling; data-fullWidth is no one's
        is_name(name, !name.starts_with("data-"))
    } else {
        // a var is a custom property: two hyphens, then a name
        name.strip_prefix("--").is_some_and(|rest| is_name(rest, false))
    };
    if !named {
        let fix = if attribute {
            "an attribute is named as HTML names it: lowercase letters and digits, in words joined by hyphens: data-tone, aria-label; and viewBox, as the browser spells it"
        } else {
            "a var is named as the CSS reads it: two hyphens, then lowercase letters and digits, in words joined by hyphens: --progress, --max-width"
        };
        return Err(doc_error(
            file,
            doc,
            "invalid-name",
            &format!("\"{name}\" is not a name"),
            fix,
        ));
    }
    if let Some(line) = first {
        return Err(doc_error(file, doc, "duplicate", &format!("{name} is already declared line {line}"), "keep one of the two lines"));
    }
    Ok(())
}

// a line of the doc comment that starts with a tag: what it declares is added to the component
// ? after a call: if it gives an error, read_tag stops and returns that error
fn read_tag(
    file: &str,
    doc: &DocLine,
    component: &mut Component,
) -> Result<(), Diag> {
    // @attr data-tone info|danger - The severity. -> "@attr", "data-tone", "info|danger", "-", then free text
    let mut words = doc.text.split_whitespace();
    match words.next() {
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
            // data-component and data-slot are kachi's own
            if name == "data-component" || name == "data-slot" {
                let fix = "rename it: data-component names a component, data-slot the slot of a part";
                return Err(doc_error(file, doc, "invalid-name", &format!("{name} is read by kachi itself"), fix));
            }
            // there or not: it can always be left out, so a ? says nothing
            if kind == "boolean" && optional {
                let fix = format!("write @attr {name} boolean");
                return Err(doc_error(file, doc, "tag-syntax", "a boolean is there or not: it takes no ?", &fix));
            }
            // a data-* attribute is the component's own, there for the style: any text, any number has no style
            if name.starts_with("data-") && (kind == "string" || kind == "number") {
                let problem = format!("{name} is a {kind}: a data-* attribute is there for the style");
                let fix = format!("write its values (@attr {name} sm|lg), or @attr {name} boolean; a free value is a @var: @var --progress number");
                return Err(doc_error(file, doc, "tag-syntax", &problem, &fix));
            }
            // the same attribute, declared above
            let first = component.attrs.iter().find(|attr| attr.name == name).map(|attr| attr.line);
            check_name(file, doc, name, true, first)?;
            component.attrs.push(Attr {
                name: name.to_string(),
                // a boolean is never required
                optional: optional || kind == "boolean",
                kind: kind.to_string(),
                doc: text,
                line: doc.line,
            });
        }
        Some("@var") => {
            // number is the only type kachi reads for now
            let (Some(name), Some("number")) = (words.next(), words.next()) else {
                return Err(syntax_error(file, doc, "@var"));
            };
            let text = read_doc(file, doc, words.next(), words)?;
            let (name, optional) = split_optional(name);
            let first = component.vars.iter().find(|var| var.name == name).map(|var| var.line);
            check_name(file, doc, name, false, first)?;
            component.vars.push(Var {
                name: name.to_string(),
                optional,
                kind: "number".to_string(),
                doc: text,
                line: doc.line,
            });
        }
        Some("@slot") => {
            // @slot one, @slot optional, @slot multiple: how many of the part its slot takes
            let fix = SLOT_FIX;
            if component.slot_line != 0 {
                return Err(written_twice(file, doc, "@slot", component.slot_line, "keep one @slot line"));
            }
            // one word, and nothing after it
            match (words.next(), words.next()) {
                (Some("one"), None) => component.slot_arity = Arity::One,
                (Some("optional"), None) => component.slot_arity = Arity::Optional,
                (Some("multiple"), None) => component.slot_arity = Arity::Multiple,
                // a list can be empty: optional adds nothing to multiple
                (Some("optional"), Some("multiple")) | (Some("multiple"), Some("optional")) => {
                    let fix = "write @slot multiple: a slot that takes a list can be left empty";
                    return Err(doc_error(file, doc, "tag-syntax", "optional and multiple together", fix));
                }
                // what a slot is for is said by the description of its part
                (Some("one" | "optional" | "multiple"), Some("-")) => {
                    let fix = "write the text above, as the description of the part: it is what its slot is for";
                    return Err(doc_error(file, doc, "tag-syntax", "text after @slot", fix));
                }
                (Some("one" | "optional" | "multiple"), Some(word)) => {
                    return Err(doc_error(file, doc, "tag-syntax", &format!("\"{word}\" after the declaration"), fix));
                }
                (Some(word), _) => {
                    return Err(doc_error(file, doc, "tag-syntax", &format!("\"{word}\" is not one, optional or multiple"), fix));
                }
                (None, _) => return Err(doc_error(file, doc, "tag-syntax", "not one, optional or multiple", fix)),
            }
            component.slot_line = doc.line;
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
            component.content = kind;
            component.content_doc = text;
            component.content_line = doc.line;
        }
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

// the doc comment of a component, line by line: its description, then its tags
// the errors found on the way are added to diags
pub fn read_comment(file: &str, lines: Vec<DocLine>, component: &mut Component, diags: &mut Vec<Diag>) {
    let mut description: Vec<String> = Vec::new();
    // the description stops at the first tag
    let mut in_description = true;
    // the tag the lines that follow are under; None after a line kachi could not read
    let mut under: Option<&'static str> = None;
    for doc in lines {
        if doc.text.starts_with('@') {
            in_description = false;
            // one error at most per line: the line is then left out
            match read_tag(file, &doc, component) {
                // the tag as TAGS writes it: a text that lives as long as the program
                Ok(()) => under = TAGS.iter().copied().find(|tag| doc.text.split_whitespace().next() == Some(*tag)),
                Err(diag) => {
                    diags.push(diag);
                    under = None;
                }
            }
        } else if in_description {
            description.push(doc.text);
        } else if let Some(tag) = under {
            // a line under a tag goes on with its text: one line per value, a longer explanation
            match component.text_of(tag) {
                Some(text) => {
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    text.push_str(&doc.text);
                }
                // @slot: reported once
                None => {
                    let fix = "write the text above the tags, as the description of the part: it is what its slot is for";
                    diags.push(doc_error(file, &doc, "tag-syntax", "text under @slot", fix));
                    under = None;
                }
            }
        }
    }
    component.description = description.join(" ");
}

// the errors found on the way are added to diags
pub fn parse_component(file: &str, src: &str, diags: &mut Vec<Diag>) -> Component {
    // components/badge.css -> badge
    let name = file.trim_start_matches("components/").trim_end_matches(".css");
    let mut component = Component::new(name, file);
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
    read_comment(file, lines, &mut component, diags);
    // @slot is about a place in a host, and the component of a file has none
    if component.slot_line != 0 {
        diags.push(Diag::new(
            file,
            component.slot_line,
            "slot-host",
            &format!("@slot: {name} fills no slot, it is the component of its file"),
            "remove the line; a part is a rule nested in its host's, with @slot in its own comment: & > div[data-slot=\"body\"] { … }",
        ));
    }
    read_rules(file, &items, &mut component, diags);
    component
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn reads_a_name_as_html_writes_it() {
        for name in ["tone", "data-full-width", "size2", "aria-label", "x-2"] {
            assert!(is_name(name, false), "{name}");
        }
        for name in ["", "Tone", "fullWidth", "2x", "-tone", "tone-", "full--width", "aria_label"] {
            assert!(!is_name(name, false), "{name}");
        }
        // an attribute keeps the capitals the browser gives it
        assert!(is_name("viewBox", true));
        assert!(!is_name("ViewBox", true));
    }

    #[test]
    fn reads_data_attributes() {
        let src = "/**\n * A card.\n *\n * @attr data-tone info|danger - The severity.\n * @attr data-size? sm|lg\n * @attr data-strong boolean - Draws the eye.\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes.len(), 0);
        assert_eq!(component.name, "card");
        assert_eq!(component.attrs.len(), 3);
        assert_eq!(component.attrs[0].name, "data-tone");
        assert_eq!(component.attrs[0].optional, false);
        assert_eq!(component.attrs[0].values(), ["info", "danger"]);
        assert_eq!(component.attrs[0].line, 4);
        assert!(component.attrs[0].is_data());
        assert_eq!(component.attrs[1].name, "data-size");
        assert_eq!(component.attrs[1].optional, true);
        // a boolean is there or not: it can always be left out
        assert_eq!(component.attrs[2].kind, "boolean");
        assert_eq!(component.attrs[2].optional, true);
        assert_eq!(component.attrs[2].values().len(), 0);
        assert_eq!(component.attrs[2].line, 6);
    }

    #[test]
    fn reads_attrs() {
        let (component, codes) = parse("/**\n * @attr value string - The text.\n * @attr aria-label? string\n * @attr loading? lazy|eager\n * @attr open boolean\n */\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.attrs.len(), 4);
        assert_eq!(component.attrs[0].name, "value");
        assert_eq!(component.attrs[0].optional, false);
        assert_eq!(component.attrs[0].kind, "string");
        assert!(!component.attrs[0].is_data());
        assert_eq!(component.attrs[1].name, "aria-label");
        assert_eq!(component.attrs[2].optional, true);
        assert_eq!(component.attrs[2].kind, "lazy|eager");
        assert_eq!(component.attrs[3].optional, true);
    }

    #[test]
    fn reports_values_empty_or_written_twice() {
        let src = "/**\n * @attr data-tone info||danger\n * @attr data-size sm|lg|sm\n * @attr loading lazy|\n * @attr mode on|off|on\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes, ["tag-syntax"; 4]);
        assert_eq!(component.attrs.len(), 0);
    }

    #[test]
    fn reports_a_type_that_does_not_fit_the_attribute() {
        let codes = |tag: &str| parse(&format!("/**\n * {tag}\n */\n")).1;
        // a boolean takes no ?
        assert_eq!(codes("@attr open? boolean"), ["tag-syntax"]);
        assert_eq!(codes("@attr data-strong? boolean"), ["tag-syntax"]);
        // a data-* attribute has values, or is boolean
        assert_eq!(codes("@attr data-id string"), ["tag-syntax"]);
        assert_eq!(codes("@attr data-count? number"), ["tag-syntax"]);
        assert_eq!(codes("@attr data-size? sm|lg").len(), 0);
    }

    #[test]
    fn reports_an_attr_type_kachi_does_not_know() {
        let mut diags = Vec::new();
        parse_component("components/card.css", "/**\n * @attr key strnig\n * @attr mode eager\n */\nsection[data-component=\"card\"] {\n}\n", &mut diags);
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
    fn reads_the_kind_of_content() {
        assert_eq!(parse("/**\n * A picture.\n */\n").0.content, Content::None);
        assert_eq!(parse("/**\n * @content\n */\n").0.content, Content::Any);
        assert_eq!(parse("/**\n * @content text\n */\n").0.content, Content::Text);
    }

    #[test]
    fn keeps_the_description_and_the_text_after_a_tag() {
        let src = "/**\n * A card: a framed block.\n *\n * For one subject.\n * @attr data-tone info|danger - The   severity.\n * @attr data-strong boolean - Draws the eye.\n * @attr id? string - Its anchor.\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes.len(), 0);
        assert_eq!(component.description, "A card: a framed block. For one subject.");
        assert_eq!(component.attrs[0].doc, "The severity.");
        assert_eq!(component.attrs[1].doc, "Draws the eye.");
        assert_eq!(component.attrs[2].doc, "Its anchor.");
        assert_eq!(parse("/**\n * @attr data-strong boolean\n */\n").0.attrs[0].doc, "");
    }

    #[test]
    fn reports_lines_kachi_cannot_read() {
        let src = "/**\n * @attr data-tone\n * @attr\n * @var --progress\n * @slot\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes, ["tag-syntax"; 4]);
        assert_eq!(component.attrs.len(), 0);
        assert_eq!(component.content, Content::None);
    }

    #[test]
    fn reads_how_many_a_slot_takes() {
        // what @slot says in the comment of a part: (how many, line of @slot)
        let read = |tags: &str| {
            let mut diags = Vec::new();
            let mut part = Component::new("card-bodies", "components/card.css");
            let lines = doc_lines(&format!("*\n{tags}\n "), 7).unwrap();
            read_comment("components/card.css", lines, &mut part, &mut diags);
            assert_eq!(diags.len(), 0);
            (part.slot_arity, part.slot_line)
        };
        assert_eq!(read(" * @slot optional"), (Arity::Optional, 8));
        assert_eq!(read(" * The paragraphs.\n * @slot multiple"), (Arity::Multiple, 9));
        assert_eq!(read(" * @slot one"), (Arity::One, 8));
        // no line: line 0, which the rule of the part reports
        assert_eq!(read(" * The paragraphs.").1, 0);
    }

    #[test]
    fn reports_a_slot_line_kachi_cannot_read() {
        let codes = |tags: &str| {
            let mut diags = Vec::new();
            let mut part = Component::new("card-bodies", "components/card.css");
            let lines = doc_lines(&format!("*\n{tags}\n "), 1).unwrap();
            read_comment("components/card.css", lines, &mut part, &mut diags);
            diags.iter().map(|diag| diag.code).collect::<Vec<_>>()
        };
        // the name of the slot is in the selector, not here
        assert_eq!(codes(" * @slot"), ["tag-syntax"]);
        assert_eq!(codes(" * @slot header"), ["tag-syntax"]);
        assert_eq!(codes(" * @slot optional optional"), ["tag-syntax"]);
        assert_eq!(codes(" * @slot one multiple"), ["tag-syntax"]);
        // a list can be empty: never both, in one order or the other
        assert_eq!(codes(" * @slot optional multiple"), ["tag-syntax"]);
        assert_eq!(codes(" * @slot multiple optional"), ["tag-syntax"]);
        assert_eq!(codes(" * @slot optional - Can be left out."), ["tag-syntax"]);
        assert_eq!(codes(" * @slot optional\n * @slot multiple"), ["duplicate"]);
    }

    #[test]
    fn refuses_a_slot_line_for_the_component_of_a_file() {
        let (component, codes) = parse("/**\n * @slot optional\n */\n");
        assert_eq!(codes, ["slot-host"]);
        assert_eq!(component.slots.len(), 0);
    }

    #[test]
    fn refuses_an_attribute_kachi_reads_itself() {
        let codes = |tag: &str| parse(&format!("/**\n * {tag}\n */\n")).1;
        assert_eq!(codes("@attr data-slot a|b"), ["invalid-name"]);
        assert_eq!(codes("@attr data-component boolean"), ["invalid-name"]);
        // without data-, it is the browser's
        assert_eq!(codes("@attr slot string"), [] as [&str; 0]);
    }

    #[test]
    fn reports_content_written_twice() {
        let mut diags = Vec::new();
        let src = "/**\n * @content\n * @content text\n */\nh2[data-component=\"card-header\"] {\n}\n";
        let component = parse_component("components/card-header.css", src, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["duplicate"]);
        assert_eq!(diags[0].message, "@content text: @content is already written line 2");
        // the first line is the one kept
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
        let src = "/**\n * @attr data-tone info | danger\n * @attr data-strong boolean Draws the eye.\n * @attr value string number\n * @slot header The title.\n * @content The content.\n * @attr data-wide boolean -\n */\nsection[data-component=\"card\"] {\n}\n";
        let mut diags = Vec::new();
        let component = parse_component("components/card.css", src, &mut diags);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["tag-syntax"; 6]);
        assert_eq!(
            diags[0].message,
            "@attr data-tone info | danger: \"|\" after the declaration, without a hyphen"
        );
        assert_eq!(diags[5].message, "@attr data-wide boolean -: no text after the hyphen");
        assert_eq!(component.attrs.len(), 0);
        assert_eq!(component.content, Content::None);
    }

    #[test]
    fn reports_names_that_are_not_names() {
        let src = "/**\n * @attr Tone info|danger\n * @attr 2x boolean\n * @attr aria_label string\n * @attr data-fullWidth boolean\n * @var --maxWidth number\n * @var progress number\n */\n";
        let (component, codes) = parse(src);
        // a var without its two hyphens is not one
        assert_eq!(codes, ["invalid-name"; 6]);
        assert_eq!(component.attrs.len(), 0);
        // a capital is the browser's spelling, not a data-* attribute's
        assert_eq!(parse("/**\n * @attr viewBox string\n */\n").1.len(), 0);
    }

    #[test]
    fn reports_a_name_declared_twice() {
        let src = "/**\n * @attr data-size sm|lg\n * @attr size number\n * @attr data-size boolean\n * @var --size number\n * @var --size? number\n */\nsection[data-component=\"card\"] {\n}\n";
        let mut diags = Vec::new();
        let component = parse_component("components/card.css", src, &mut diags);
        // the same attribute twice, the same var twice
        let errors: Vec<(&str, usize)> = diags.iter().map(|diag| (diag.code, diag.line)).collect();
        assert_eq!(errors, [("duplicate", 4), ("duplicate", 6)]);
        assert_eq!(diags[0].message, "@attr data-size boolean: data-size is already declared line 2");
        // data-size, size and the var --size are three things for HTML: a reader says if it cannot tell them apart
        assert_eq!(component.attrs.len(), 2);
        assert_eq!(component.vars.len(), 1);
    }

    #[test]
    fn reports_an_unknown_tag() {
        let src = "/**\n * A badge.\n * @atr data-tone info|danger\n * @something\n */\nspan[data-component=\"badge\"] {\n}\n";
        let mut diags = Vec::new();
        parse_component("components/badge.css", src, &mut diags);
        assert_eq!(diags.len(), 2);
        assert_eq!(diags[0].code, "unknown-tag");
        assert_eq!(diags[0].file, "components/badge.css");
        assert_eq!(diags[0].line, 3);
        assert_eq!(diags[0].message, "@atr: unknown tag");
        assert!(diags[0].fix.starts_with("did you mean @attr?"));
        assert!(diags[1].fix.starts_with("use one of the tags"));
    }

    #[test]
    fn reads_vars() {
        let (component, codes) = parse("/**\n * @var --progress number - How far.\n * @var --max-width? number\n * @var --size length\n * @var\n */\n");
        assert_eq!(codes, ["tag-syntax"; 2]);
        assert_eq!(component.vars.len(), 2);
        assert_eq!(component.vars[0].name, "--progress");
        assert_eq!(component.vars[0].doc, "How far.");
        assert!(!component.vars[0].optional);
        assert_eq!(component.vars[1].name, "--max-width");
        assert!(component.vars[1].optional);
    }

    #[test]
    fn reads_the_lines_under_a_tag_as_its_text() {
        let src = "/**\n * A badge.\n * @attr data-tone info|danger - The kind of status.\n *   - info: a neutral fact\n *\n *   - danger: a problem\n * @attr data-strong boolean\n * Draws the eye.\n * @var --progress number\n * @content text - The label,\n * short.\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes.len(), 0);
        // one line of text per line of the comment
        assert_eq!(component.attrs[0].doc, "The kind of status.\n- info: a neutral fact\n- danger: a problem");
        // with nothing after the declaration, the text starts under it
        assert_eq!(component.attrs[1].doc, "Draws the eye.");
        assert_eq!(component.vars[0].doc, "");
        assert_eq!(component.content_doc, "The label,\nshort.");
        assert_eq!(component.description, "A badge.");
    }

    #[test]
    fn does_not_read_the_lines_under_a_tag_without_text() {
        // a line kachi could not read: what is under it is left out, with no second error
        let (component, codes) = parse("/**\n * @attr data-tone\n *   - info: a neutral fact\n * @attr data-strong boolean\n */\n");
        assert_eq!(codes, ["tag-syntax"]);
        assert_eq!(component.attrs[0].doc, "");
        // @slot takes no text: said once
        let mut diags = Vec::new();
        let mut part = Component::new("", "components/card.css");
        let lines = doc_lines("*\n * A title.\n * @slot optional\n * Can be left out,\n * really.\n ", 1).unwrap();
        read_comment("components/card.css", lines, &mut part, &mut diags);
        let errors: Vec<(&str, usize)> = diags.iter().map(|diag| (diag.code, diag.line)).collect();
        assert_eq!(errors, [("tag-syntax", 4)]);
        assert_eq!(diags[0].message, "Can be left out,: text under @slot");
    }

    #[test]
    fn reads_the_first_doc_comment_outside_the_rules() {
        let (component, codes) = parse("/* a plain comment */\n\n/**\n * A card.\n * @attr data-strong boolean\n */\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.description, "A card.");
        assert_eq!(component.attrs.len(), 1);
        // a /** inside a string or inside a rule is not the file's doc comment
        let (component, codes) = parse_file("section[data-component=\"card\"] {\n  content: \"/** @attr fake boolean */\";\n  /** @attr inner boolean */\n}\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.attrs.len(), 0);
    }
}
