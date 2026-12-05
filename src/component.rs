use serde::Serialize;

use crate::diag::Diag;
use crate::suggest::did_you_mean;

// the tags a doc comment can use
const TAGS: [&str; 7] = [
    "@variant", "@flag", "@attr", "@slot", "@children", "@host", "@example",
];

// a variant from the doc comment: @variant tone info|danger
#[derive(Debug, Serialize)]
pub struct Variant {
    pub name: String,
    // @variant size? sm|lg: the attribute can be left out
    pub optional: bool,
    pub values: Vec<String>,
    // in the component's file, from 1
    pub line: usize,
}

// a flag from the doc comment, present or absent: @flag strong
#[derive(Debug, Serialize)]
pub struct Flag {
    pub name: String,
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
    pub line: usize,
}

// how many components a slot takes
// in JSON: "one", "zeroOrOne", "oneOrMore", "zeroOrMore"
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Count {
    // CardHeader
    One,
    // CardHeader?
    ZeroOrOne,
    // CardBody+
    OneOrMore,
    // ListItem*
    ZeroOrMore,
}

// a named place for another component: @slot header: CardHeader?
#[derive(Debug, Serialize)]
pub struct Slot {
    // the name the component gives the place: header
    pub name: String,
    // the component that fills it: CardHeader
    pub component: String,
    pub count: Count,
    pub line: usize,
}

// the free content a component takes between its tags
// in JSON: "none", "any", "text"
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Children {
    // no @children line
    None,
    // @children
    Any,
    // @children text
    Text,
}

// what kachi understood of a component's file
#[derive(Serialize)]
pub struct Component {
    // Badge
    pub name: String,
    // its name in the design system: components/Badge.css
    pub file: String,
    pub variants: Vec<Variant>,
    pub flags: Vec<Flag>,
    pub attrs: Vec<Attr>,
    // in the order they are rendered: the order of the @slot lines
    pub slots: Vec<Slot>,
    pub children: Children,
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

// CardBody+ -> ("CardBody", Count::OneOrMore): the last character says how many
fn split_count(target: &str) -> (&str, Count) {
    if let Some(name) = target.strip_suffix('?') {
        (name, Count::ZeroOrOne)
    } else if let Some(name) = target.strip_suffix('+') {
        (name, Count::OneOrMore)
    } else if let Some(name) = target.strip_suffix('*') {
        (name, Count::ZeroOrMore)
    } else {
        (target, Count::One)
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
            "write @slot header: CardHeader (CardHeader? for zero or one, CardBody+ for one or more, ListItem* for any number)",
        ),
        "@host" => (
            "host-syntax",
            "no component",
            "write @host Card, or @host Card|Dialog",
        ),
        // the last tag with a syntax of its own
        _ => (
            "children-syntax",
            "not a form kachi knows",
            "write @children alone (any content) or @children text (text only); a named place for a component is @slot header: CardHeader",
        ),
    };
    Diag {
        file: file.to_string(),
        line: doc.line,
        code,
        // the line as written, then what is wrong with it
        message: format!("{}: {problem}", doc.text),
        fix: fix.to_string(),
    }
}

// a component with both @slot and @children: where would the free content go?
fn slots_and_children(file: &str, doc: &DocLine) -> Diag {
    Diag {
        file: file.to_string(),
        line: doc.line,
        code: "slots-and-children",
        message: format!("{}: a component takes slots or free content, not both", doc.text),
        fix: "keep the @slot lines or @children; free content among slots is a slot of its own: @slot body: CardBody, where CardBody takes @children".to_string(),
    }
}

// the errors found on the way are added to diags
pub fn parse_component(file: &str, src: &str, diags: &mut Vec<Diag>) -> Component {
    let mut variants = Vec::new();
    let mut flags = Vec::new();
    let mut attrs = Vec::new();
    let mut slots = Vec::new();
    let mut children = Children::None;
    let mut hosts = Vec::new();
    let mut host_line = 0;
    for doc in doc_lines(src) {
        // @variant tone info|danger The severity. -> "@variant", "tone", "info|danger", then free text
        let mut words = doc.text.split_whitespace();
        match words.next() {
            Some("@variant") => {
                let (Some(name), Some(values)) = (words.next(), words.next()) else {
                    diags.push(syntax_error(file, &doc, "@variant"));
                    continue;
                };
                let (name, optional) = split_optional(name);
                variants.push(Variant {
                    name: name.to_string(),
                    optional,
                    values: values.split('|').map(|value| value.to_string()).collect(),
                    line: doc.line,
                });
            }
            Some("@flag") => {
                let Some(name) = words.next() else {
                    diags.push(syntax_error(file, &doc, "@flag"));
                    continue;
                };
                flags.push(Flag {
                    name: name.to_string(),
                    line: doc.line,
                });
            }
            Some("@attr") => {
                let (Some(name), Some(kind)) = (words.next(), words.next()) else {
                    diags.push(syntax_error(file, &doc, "@attr"));
                    continue;
                };
                let (name, optional) = split_optional(name);
                attrs.push(Attr {
                    name: name.to_string(),
                    optional,
                    kind: kind.to_string(),
                    line: doc.line,
                });
            }
            Some("@slot") => {
                let (Some(name), Some(target)) = (words.next(), words.next()) else {
                    diags.push(syntax_error(file, &doc, "@slot"));
                    continue;
                };
                // the colon is required: it tells the slot's name from the text about a tag
                let Some(name) = name.strip_suffix(':') else {
                    diags.push(syntax_error(file, &doc, "@slot"));
                    continue;
                };
                if children != Children::None {
                    diags.push(slots_and_children(file, &doc));
                    continue;
                }
                let (component, count) = split_count(target);
                slots.push(Slot {
                    name: name.to_string(),
                    component: component.to_string(),
                    count,
                    line: doc.line,
                });
            }
            Some("@children") => {
                let kind = match words.next() {
                    None => Children::Any,
                    Some("text") => Children::Text,
                    // a bare @children takes no text: what it holds goes in the description
                    Some(_) => {
                        diags.push(syntax_error(file, &doc, "@children"));
                        continue;
                    }
                };
                if !slots.is_empty() {
                    diags.push(slots_and_children(file, &doc));
                    continue;
                }
                children = kind;
            }
            Some("@host") => {
                let Some(names) = words.next() else {
                    diags.push(syntax_error(file, &doc, "@host"));
                    continue;
                };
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
            // the description, or the HTML under @example
            _ => {}
        }
    }
    // components/Badge.css -> Badge
    let name = file.trim_start_matches("components/").trim_end_matches(".css");
    Component {
        name: name.to_string(),
        file: file.to_string(),
        variants,
        flags,
        attrs,
        slots,
        children,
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
        let src = "/**\n * A card.\n *\n * @variant tone info|danger The severity.\n * @variant size? sm|lg\n * @flag strong Draws the eye.\n */\n";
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
        let (component, _) = parse("/**\n * @attr value string The text.\n * @attr loading? lazy|eager\n */\n");
        assert_eq!(component.attrs.len(), 2);
        assert_eq!(component.attrs[0].name, "value");
        assert_eq!(component.attrs[0].optional, false);
        assert_eq!(component.attrs[0].kind, "string");
        assert_eq!(component.attrs[1].name, "loading");
        assert_eq!(component.attrs[1].optional, true);
        assert_eq!(component.attrs[1].kind, "lazy|eager");
    }

    #[test]
    fn reads_slots_in_order() {
        let src = "/**\n * @slot header: CardHeader? The title.\n * @slot bodies: CardBody+\n * @slot items: ListItem*\n * @slot legend: Legend\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(codes.len(), 0);
        assert_eq!(component.slots.len(), 4);
        assert_eq!(component.slots[0].name, "header");
        assert_eq!(component.slots[0].component, "CardHeader");
        assert_eq!(component.slots[0].count, Count::ZeroOrOne);
        assert_eq!(component.slots[1].count, Count::OneOrMore);
        assert_eq!(component.slots[2].count, Count::ZeroOrMore);
        assert_eq!(component.slots[3].component, "Legend");
        assert_eq!(component.slots[3].count, Count::One);
        assert_eq!(component.slots[3].line, 5);
    }

    #[test]
    fn reads_the_kind_of_children() {
        assert_eq!(parse("/**\n * A picture.\n */\n").0.children, Children::None);
        assert_eq!(parse("/**\n * @children\n */\n").0.children, Children::Any);
        assert_eq!(parse("/**\n * @children text The label.\n */\n").0.children, Children::Text);
    }

    #[test]
    fn reads_hosts() {
        let (component, codes) = parse("/**\n * A body.\n * @host Card|Dialog\n */\n");
        assert_eq!(codes.len(), 0);
        assert_eq!(component.hosts, ["Card", "Dialog"]);
        assert_eq!(component.host_line, 3);
    }

    #[test]
    fn reports_lines_kachi_cannot_read() {
        let src = "/**\n * @variant tone\n * @flag\n * @attr value\n * @slot header CardHeader\n * @slot header:\n * @children The content.\n * @host\n */\n";
        let (component, codes) = parse(src);
        assert_eq!(
            codes,
            [
                "variant-syntax",
                "flag-syntax",
                "attr-syntax",
                "slot-syntax",
                "slot-syntax",
                "children-syntax",
                "host-syntax"
            ]
        );
        assert_eq!(component.slots.len(), 0);
        assert_eq!(component.children, Children::None);
        assert_eq!(component.hosts.len(), 0);
    }

    #[test]
    fn reports_slots_with_children() {
        let (component, codes) = parse("/**\n * @slot header: CardHeader\n * @children\n */\n");
        assert_eq!(codes, ["slots-and-children"]);
        assert_eq!(component.slots.len(), 1);
        let (component, codes) = parse("/**\n * @children\n * @slot header: CardHeader\n */\n");
        assert_eq!(codes, ["slots-and-children"]);
        assert_eq!(component.children, Children::Any);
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
    }
}
