use serde::Serialize;

use crate::diag::Diag;
use crate::suggest::did_you_mean;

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

// what kachi understood of a component's file
#[derive(Serialize)]
pub struct Component {
    // Badge
    pub name: String,
    // its name in the design system: components/Badge.css
    pub file: String,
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
    Diag {
        file: file.to_string(),
        line: doc.line,
        code,
        // the line as written, then what is wrong with it
        message: format!("{}: {problem}", doc.text),
        fix: fix.to_string(),
    }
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
fn name_error(
    file: &str,
    doc: &DocLine,
    name: &str,
    hyphens: bool,
    taken: &mut Vec<(String, usize)>,
) -> Option<Diag> {
    if !is_name(name, hyphens) {
        let fix = if hyphens {
            "a name starts with a lowercase letter, then letters, digits and hyphens: aria-label"
        } else {
            "a name starts with a lowercase letter, then letters and digits: tone, fullWidth"
        };
        return Some(doc_error(
            file,
            doc,
            "invalid-name",
            &format!("\"{name}\" is not a name"),
            fix,
        ));
    }
    if let Some((_, line)) = taken.iter().find(|(other, _)| other == name) {
        return Some(doc_error(
            file,
            doc,
            "duplicate-name",
            &format!("{name} is already declared line {line}"),
            "rename one of them: variants, flags, attributes and slots share their names",
        ));
    }
    taken.push((name.to_string(), doc.line));
    None
}

// the errors found on the way are added to diags
pub fn parse_component(file: &str, src: &str, diags: &mut Vec<Diag>) -> Component {
    let mut description: Vec<String> = Vec::new();
    let mut variants = Vec::new();
    let mut flags = Vec::new();
    let mut attrs = Vec::new();
    let mut slots = Vec::new();
    let mut content = Content::None;
    let mut content_doc = String::new();
    let mut hosts = Vec::new();
    let mut host_line = 0;
    let mut taken = Vec::new();
    // the description stops at the first tag
    let mut in_description = true;
    for doc in doc_lines(src) {
        if doc.text.starts_with('@') {
            in_description = false;
        }
        // @variant tone info|danger The severity. -> "@variant", "tone", "info|danger", then free text
        let mut words = doc.text.split_whitespace();
        match words.next() {
            Some("@variant") => {
                let (Some(name), Some(values)) = (words.next(), words.next()) else {
                    diags.push(syntax_error(file, &doc, "@variant"));
                    continue;
                };
                let text = match read_doc(file, &doc, words.next(), words) {
                    Ok(text) => text,
                    Err(diag) => {
                        diags.push(diag);
                        continue;
                    }
                };
                let (name, optional) = split_optional(name);
                if let Some(diag) = name_error(file, &doc, name, false, &mut taken) {
                    diags.push(diag);
                    continue;
                }
                variants.push(Variant {
                    name: name.to_string(),
                    optional,
                    values: values.split('|').map(|value| value.to_string()).collect(),
                    doc: text,
                    line: doc.line,
                });
            }
            Some("@flag") => {
                let Some(name) = words.next() else {
                    diags.push(syntax_error(file, &doc, "@flag"));
                    continue;
                };
                let text = match read_doc(file, &doc, words.next(), words) {
                    Ok(text) => text,
                    Err(diag) => {
                        diags.push(diag);
                        continue;
                    }
                };
                if let Some(diag) = name_error(file, &doc, name, false, &mut taken) {
                    diags.push(diag);
                    continue;
                }
                flags.push(Flag {
                    name: name.to_string(),
                    doc: text,
                    line: doc.line,
                });
            }
            Some("@attr") => {
                let (Some(name), Some(kind)) = (words.next(), words.next()) else {
                    diags.push(syntax_error(file, &doc, "@attr"));
                    continue;
                };
                let text = match read_doc(file, &doc, words.next(), words) {
                    Ok(text) => text,
                    Err(diag) => {
                        diags.push(diag);
                        continue;
                    }
                };
                let (name, optional) = split_optional(name);
                // an attribute keeps HTML's spelling: aria-label
                if let Some(diag) = name_error(file, &doc, name, true, &mut taken) {
                    diags.push(diag);
                    continue;
                }
                attrs.push(Attr {
                    name: name.to_string(),
                    optional,
                    kind: kind.to_string(),
                    doc: text,
                    line: doc.line,
                });
            }
            Some("@slot") => {
                let (Some(name), Some(target)) = (words.next(), words.next()) else {
                    diags.push(syntax_error(file, &doc, "@slot"));
                    continue;
                };
                if content != Content::None {
                    diags.push(slots_and_content(file, &doc));
                    continue;
                }
                let text = match read_doc(file, &doc, words.next(), words) {
                    Ok(text) => text,
                    Err(diag) => {
                        diags.push(diag);
                        continue;
                    }
                };
                let (name, optional) = split_optional(name);
                // a + after the component: the slot takes several of them
                let (component, multiple) = match target.strip_suffix('+') {
                    Some(component) => (component, true),
                    None => (target, false),
                };
                if !is_component_name(component) {
                    diags.push(component_name_error(file, &doc, component));
                    continue;
                }
                if let Some(diag) = name_error(file, &doc, name, false, &mut taken) {
                    diags.push(diag);
                    continue;
                }
                slots.push(Slot {
                    name: name.to_string(),
                    optional,
                    component: component.to_string(),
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
                let text = match read_doc(file, &doc, next, words) {
                    Ok(text) => text,
                    Err(diag) => {
                        diags.push(diag);
                        continue;
                    }
                };
                if !slots.is_empty() {
                    diags.push(slots_and_content(file, &doc));
                    continue;
                }
                content = kind;
                content_doc = text;
            }
            Some("@host") => {
                // the hosts and nothing after them: @host has no text
                let (Some(names), None) = (words.next(), words.next()) else {
                    diags.push(syntax_error(file, &doc, "@host"));
                    continue;
                };
                // one wrong name spoils the line: none of its hosts is kept
                if let Some(wrong) = names.split('|').find(|name| !is_component_name(name)) {
                    diags.push(component_name_error(file, &doc, wrong));
                    continue;
                }
                hosts = names.split('|').map(|name| name.to_string()).collect();
                host_line = doc.line;
            }
            // the HTML of an example is not read
            Some("@example") => {}
            // any other word starting with @ is a tag kachi does not know
            Some(word) if word.starts_with('@') => {
                let list = TAGS.join(", ");
                let fix = match did_you_mean(word, &TAGS) {
                    Some(tag) => format!("did you mean {tag}? the tags are {list}"),
                    None => format!("use one of the tags: {list}"),
                };
                diags.push(Diag {
                    file: file.to_string(),
                    line: doc.line,
                    code: "unknown-tag",
                    message: format!("{word}: unknown tag"),
                    fix,
                });
            }
            // text: the description before the first tag; after it, the HTML under @example
            _ => {
                if in_description {
                    description.push(doc.text);
                }
            }
        }
    }
    // components/Badge.css -> Badge
    let name = file.trim_start_matches("components/").trim_end_matches(".css");
    Component {
        name: name.to_string(),
        file: file.to_string(),
        description: description.join(" "),
        variants,
        flags,
        attrs,
        slots,
        content,
        content_doc,
        hosts,
        host_line,
    }
}

// a line of a component's doc comment, without the * that starts it
struct DocLine {
    text: String,
    // in the component's file, from 1
    line: usize,
}

fn doc_lines(src: &str) -> Vec<DocLine> {
    // the doc comment is the first /** … */ of the file; without one, there are no lines
    let Some(start) = src.find("/**") else {
        return Vec::new();
    };
    let body = &src[start + 3..];
    // a comment left open runs to the end of the file
    let body = match body.find("*/") {
        Some(end) => &body[..end],
        None => body,
    };
    // the comment's first line is one more than the line breaks before it
    let first = src[..start].matches('\n').count() + 1;
    let mut lines = Vec::new();
    for (index, text) in body.lines().enumerate() {
        let text = text.trim().trim_start_matches('*').trim();
        // empty lines only space the comment out
        if !text.is_empty() {
            lines.push(DocLine {
                text: text.to_string(),
                line: first + index,
            });
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_doc_lines() {
        let src = "/**\n * A short status label.\n *\n * @variant tone info|danger\n */\nspan[data-component=\"Badge\"] {\n}\n";
        let lines = doc_lines(src);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "A short status label.");
        assert_eq!(lines[0].line, 2);
        assert_eq!(lines[1].text, "@variant tone info|danger");
        assert_eq!(lines[1].line, 4);
    }

    #[test]
    fn reads_no_line_without_a_doc_comment() {
        let src = "span[data-component=\"Badge\"] {\n}\n";
        assert_eq!(doc_lines(src).len(), 0);
    }

    #[test]
    fn skips_a_plain_comment_before_the_doc_comment() {
        let src = "/* a plain comment */\n\n/**\n * A badge.\n * @flag strong\n */\nspan[data-component=\"Badge\"] {\n}\n";
        let lines = doc_lines(src);
        assert_eq!(lines[0].text, "A badge.");
        assert_eq!(lines[0].line, 4);
        assert_eq!(lines[1].text, "@flag strong");
    }

    // the component and the codes of the errors found while reading it
    fn parse(src: &str) -> (Component, Vec<&'static str>) {
        let mut diags = Vec::new();
        let component = parse_component("components/Card.css", src, &mut diags);
        (component, diags.iter().map(|diag| diag.code).collect())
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
        let src = "/**\n * @variant tone info | danger\n * @flag strong Draws the eye.\n * @attr value string number\n * @slot header CardHeader CardBody\n * @content The content.\n * @flag wide -\n */\n";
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
        let src = "/**\n * @variant size sm|lg\n * @attr size number\n * @slot size CardHeader\n * @flag size\n * @flag strong\n */\n";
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
        let src = "/**\n * A badge.\n * @varient tone info|danger\n * @something\n */\n";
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
}
