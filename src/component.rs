use serde::Serialize;

use crate::diag::Diag;
use crate::suggest::did_you_mean;

// the tags a doc comment can use
const TAGS: [&str; 6] = ["@variant", "@flag", "@attr", "@children", "@parent", "@example"];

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
    pub kind: String,
    pub line: usize,
}

// how many of a part its parent takes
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

// a part from the doc comment: @children header: CardHeader?
#[derive(Debug, PartialEq, Serialize)]
pub struct Part {
    // the name the parent gives it: header
    pub field: String,
    // the component that fills it: CardHeader
    pub component: String,
    pub count: Count,
    pub line: usize,
}

// what a component takes between its tags
// in JSON: { "kind": "text" }, or { "kind": "parts", "parts": […] }
#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "kind", content = "parts", rename_all = "camelCase")]
pub enum Children {
    // no @children line
    Nothing,
    // @children
    Any,
    // @children text
    Text,
    // one @children field: Component line per part
    Parts(Vec<Part>),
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
    pub children: Children,
    // @parent Card: the components this one is a part of; empty for a component of its own
    pub parents: Vec<String>,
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

// a tag's line that is cut short: what is missing, and how to write it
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
        "@parent" => (
            "parent-syntax",
            "no name",
            "write @parent Card (or @parent Card or Dialog)",
        ),
        // the last tag with a syntax of its own
        _ => (
            "children-syntax",
            "no component for the part",
            "write @children header: CardHeader (CardHeader? for zero or one, CardBody+ for one or more, ListItem* for any number)",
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

// the errors found on the way are added to diags
pub fn parse_component(file: &str, src: &str, diags: &mut Vec<Diag>) -> Component {
    let mut variants = Vec::new();
    let mut flags = Vec::new();
    let mut attrs = Vec::new();
    let mut children = Children::Nothing;
    let mut parents = Vec::new();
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
            Some("@parent") => {
                // @parent Card or Dialog: "or" only joins the names
                parents = words
                    .filter(|word| *word != "or")
                    .map(|word| word.to_string())
                    .collect();
                if parents.is_empty() {
                    diags.push(syntax_error(file, &doc, "@parent"));
                }
            }
            // the word after @children says which kind it is
            Some("@children") => match words.next() {
                None => children = Children::Any,
                Some("text") => children = Children::Text,
                // @children header: CardHeader?
                Some(field) => {
                    let Some(target) = words.next() else {
                        diags.push(syntax_error(file, &doc, "@children"));
                        continue;
                    };
                    let (component, count) = split_count(target);
                    let part = Part {
                        field: field.trim_end_matches(':').to_string(),
                        component: component.to_string(),
                        count,
                        line: doc.line,
                    };
                    // the first part starts the list, the next ones join it
                    match &mut children {
                        Children::Parts(parts) => parts.push(part),
                        _ => children = Children::Parts(vec![part]),
                    }
                }
            },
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
        children,
        parents,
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

    #[test]
    fn reads_variants_and_flags() {
        let src = "/**\n * A short status label.\n *\n * @variant tone info|danger The severity.\n * @variant size? sm|lg\n * @flag strong Draws the eye.\n */\nspan[data-component=\"Badge\"] {\n}\n";
        let component = parse_component("components/Badge.css", src, &mut Vec::new());
        assert_eq!(component.name, "Badge");
        assert_eq!(component.variants.len(), 2);
        assert_eq!(component.variants[0].name, "tone");
        assert_eq!(component.variants[0].optional, false);
        assert_eq!(component.variants[0].values, ["info", "danger"]);
        assert_eq!(component.variants[0].line, 4);
        assert_eq!(component.variants[1].name, "size");
        assert_eq!(component.variants[1].optional, true);
        assert_eq!(component.variants[1].values, ["sm", "lg"]);
        assert_eq!(component.flags.len(), 1);
        assert_eq!(component.flags[0].name, "strong");
        assert_eq!(component.flags[0].line, 6);
    }

    #[test]
    fn reports_lines_cut_short() {
        let src = "/**\n * @variant tone\n * @flag\n * @attr value\n * @parent\n * @children header:\n */\n";
        let mut diags = Vec::new();
        let component = parse_component("components/Badge.css", src, &mut diags);
        assert_eq!(component.variants.len(), 0);
        assert_eq!(component.flags.len(), 0);
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(
            codes,
            ["variant-syntax", "flag-syntax", "attr-syntax", "parent-syntax", "children-syntax"]
        );
        assert_eq!(diags[0].file, "components/Badge.css");
        assert_eq!(diags[0].line, 2);
        assert_eq!(diags[0].message, "@variant tone: not a name and its values");
    }

    #[test]
    fn reports_an_unknown_tag() {
        let src = "/**\n * A badge.\n * @varient tone info|danger\n * @something\n */\n";
        let mut diags = Vec::new();
        parse_component("components/Badge.css", src, &mut diags);
        assert_eq!(diags.len(), 2);
        assert_eq!(diags[0].code, "unknown-tag");
        assert_eq!(diags[0].line, 3);
        assert_eq!(diags[0].message, "@varient: unknown tag");
        assert!(diags[0].fix.starts_with("did you mean @variant?"));
        assert!(diags[1].fix.starts_with("use one of the tags"));
    }

    #[test]
    fn reads_attrs() {
        let src = "/**\n * @attr value string The text.\n * @attr loading? lazy|eager\n */\n";
        let component = parse_component("components/TextField.css", src, &mut Vec::new());
        assert_eq!(component.attrs.len(), 2);
        assert_eq!(component.attrs[0].name, "value");
        assert_eq!(component.attrs[0].optional, false);
        assert_eq!(component.attrs[0].kind, "string");
        assert_eq!(component.attrs[1].name, "loading");
        assert_eq!(component.attrs[1].optional, true);
        assert_eq!(component.attrs[1].kind, "lazy|eager");
        assert_eq!(component.attrs[1].line, 3);
    }

    #[test]
    fn reads_parents() {
        let component = parse_component("components/CardBody.css", "/**\n * @parent Card or Dialog\n */\n", &mut Vec::new());
        assert_eq!(component.parents, ["Card", "Dialog"]);
    }

    #[test]
    fn reads_the_kind_of_children() {
        let nothing = parse_component("components/Avatar.css", "/**\n * A picture.\n */\n", &mut Vec::new());
        assert_eq!(nothing.children, Children::Nothing);
        let any = parse_component("components/Stack.css", "/**\n * @children\n */\n", &mut Vec::new());
        assert_eq!(any.children, Children::Any);
        let text = parse_component("components/Badge.css", "/**\n * @children text\n */\n", &mut Vec::new());
        assert_eq!(text.children, Children::Text);
    }

    #[test]
    fn reads_parts() {
        let src = "/**\n * @children header: CardHeader?\n * @children bodies: CardBody+\n * @children items: ListItem*\n * @children legend: FieldsetLegend The title.\n */\n";
        let component = parse_component("components/Card.css", src, &mut Vec::new());
        let Children::Parts(parts) = component.children else {
            panic!("expected parts");
        };
        assert_eq!(parts.len(), 4);
        assert_eq!(parts[0].field, "header");
        assert_eq!(parts[0].component, "CardHeader");
        assert_eq!(parts[0].count, Count::ZeroOrOne);
        assert_eq!(parts[1].count, Count::OneOrMore);
        assert_eq!(parts[2].count, Count::ZeroOrMore);
        assert_eq!(parts[3].component, "FieldsetLegend");
        assert_eq!(parts[3].count, Count::One);
        assert_eq!(parts[3].line, 5);
    }

    #[test]
    fn does_not_read_an_example_as_tags() {
        let src = "/**\n * @flag strong\n * @example\n *   <span data-component=\"Badge\">@flag fake</span>\n */\n";
        let component = parse_component("components/Badge.css", src, &mut Vec::new());
        assert_eq!(component.flags.len(), 1);
    }
}
