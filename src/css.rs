// The only module that talks to cssparser. cssparser cuts the text into tokens the way the CSS
// specification says (strings, comments, urls, escapes). This module reads them twice: once to
// check that the CSS is well formed, once to group it into the few things kachi reads:
// comments, declarations and blocks, each with its line.
//
// What it does not read is an error, never a guess.

use cssparser::{ParseError, Parser, Token};

use crate::diag::Diag;

// what a stylesheet or a block holds, in the order it is written
#[derive(Debug)]
pub enum Item {
    // /* text */, when it stands on its own (not inside a declaration or a selector)
    Comment { text: String, line: usize },
    // property: value;
    Declaration {
        // one name
        property: String,
        // as written, without the comments inside it
        value: String,
        line: usize,
    },
    // prelude { items }: a rule and its selector, or an at-rule and what follows its name
    Block {
        prelude: String,
        line: usize,
        items: Vec<Item>,
    },
}

// something kachi cannot read
struct Problem {
    line: usize,
    message: String,
    fix: String,
    // something is left open: what comes after it is misread, so it explains the other problems
    unclosed: bool,
}

fn unclosed(line: usize, what: &str, closer: &str) -> Problem {
    Problem {
        line,
        message: format!("{what} is not closed"),
        fix: format!("add the missing {closer}"),
        unclosed: true,
    }
}

fn problem(line: usize, message: &str, fix: &str) -> Problem {
    Problem {
        line,
        message: message.to_string(),
        fix: fix.to_string(),
        unclosed: false,
    }
}

// the line the parser is at, from 1 (cssparser counts from 0)
fn line_of(parser: &Parser) -> usize {
    parser.current_source_location().line as usize + 1
}

// the tokens that open something closed further on: ( [ { and function(
fn opens(token: &Token) -> bool {
    matches!(
        token,
        Token::Function(_)
            | Token::ParenthesisBlock
            | Token::SquareBracketBlock
            | Token::CurlyBracketBlock
    )
}

// first pass: is the CSS well formed? Walks every token, down into what ( [ { open
fn check(parser: &mut Parser, src: &str, problems: &mut Vec<Problem>) {
    loop {
        let line = line_of(parser);
        let start = parser.position();
        // the token is cloned to let go of the parser before it is used again
        let Ok(token) = parser.next_including_whitespace_and_comments().cloned() else {
            break;
        };
        let text = parser.slice_from(start);
        match token {
            // CSS closes a comment and a string at the end of the file: kachi asks for the end
            Token::Comment(_) if text.len() < 4 || !text.ends_with("*/") => {
                problems.push(unclosed(line, "a comment", "*/"));
            }
            Token::QuotedString(_) if text.len() < 2 || !text.ends_with(&text[..1]) => {
                problems.push(unclosed(line, "a string", "quote"));
            }
            Token::BadString(_) => problems.push(problem(
                line,
                "a string is not closed before the end of its line",
                "close it with the quote it starts with",
            )),
            Token::BadUrl(_) => problems.push(problem(
                line,
                "url(…) is not written correctly",
                "write url(\"…\"), with the address between quotes",
            )),
            Token::CloseParenthesis | Token::CloseSquareBracket | Token::CloseCurlyBracket => {
                problems.push(problem(
                    line,
                    "a closing ), ] or } with nothing to close",
                    "remove it, or add the opening one",
                ));
            }
            _ if opens(&token) => {
                let closer = match token {
                    Token::SquareBracketBlock => "]",
                    Token::CurlyBracketBlock => "}",
                    _ => ")",
                };
                // the closure cannot fail: its error type is never built
                let _ = parser.parse_nested_block(|parser| -> Result<(), ParseError<()>> {
                    check(parser, src, problems);
                    // the content is read: what follows is the closer, unless the file ended
                    if !src[parser.position().byte_index()..].starts_with(closer) {
                        problems.push(unclosed(line, &format!("the {text} that opens here"), closer));
                    }
                    Ok(())
                });
            }
            _ => {}
        }
    }
}

// second pass, on well formed CSS: the items of the stylesheet, or of the block the parser is in
fn read_items(parser: &mut Parser, problems: &mut Vec<Problem>) -> Vec<Item> {
    let mut items = Vec::new();
    loop {
        let line = line_of(parser);
        let start = parser.position();
        let Ok(token) = parser.next_including_whitespace_and_comments().cloned() else {
            break;
        };
        match token {
            Token::WhiteSpace(_) | Token::Semicolon => {}
            Token::Comment(text) => items.push(Item::Comment {
                text: text.to_string(),
                line,
            }),
            // anything else starts a declaration or a block
            _ => {
                skip_content(parser, &token);
                let first = parser.slice_from(start).to_string();
                if let Some(item) = read_statement(parser, &token, first, line, problems) {
                    items.push(item);
                }
            }
        }
    }
    items
}

// after a token that opens ( [ { : moves the parser past what it holds and its closer
fn skip_content(parser: &mut Parser, token: &Token) {
    if opens(token) {
        let _ = parser.parse_nested_block(|parser| -> Result<(), ParseError<()>> {
            while parser.next().is_ok() {}
            Ok(())
        });
    }
}

// a declaration (name: value;) or a block (prelude { … }), whose first token is read
fn read_statement(
    parser: &mut Parser,
    first: &Token,
    // the text read so far, without comments: it starts as the first token
    mut text: String,
    line: usize,
    problems: &mut Vec<Problem>,
) -> Option<Item> {
    // a declaration starts with a name; the text of the first token is that name
    let name = match first {
        Token::Ident(_) => text.clone(),
        _ => String::new(),
    };
    // a custom property can hold anything, a { } block too: --x: { a: b };
    let custom = name.starts_with("--");
    // where the colon of a declaration is in text
    let mut colon = None;
    loop {
        let start = parser.position();
        let Ok(token) = parser.next_including_whitespace_and_comments().cloned() else {
            break;
        };
        match token {
            Token::Semicolon => break,
            // a comment inside a declaration or a selector separates like a space
            Token::Comment(_) => text.push(' '),
            Token::CurlyBracketBlock if !custom => {
                let mut items = Vec::new();
                let _ = parser.parse_nested_block(|parser| -> Result<(), ParseError<()>> {
                    items = read_items(parser, problems);
                    Ok(())
                });
                return Some(Item::Block {
                    prelude: text.trim().to_string(),
                    line,
                    items,
                });
            }
            // a colon right after the name, with nothing but spaces between them
            Token::Colon if colon.is_none() && !name.is_empty() && text.trim() == name => {
                colon = Some(text.len());
                text.push(':');
            }
            _ => {
                skip_content(parser, &token);
                text.push_str(parser.slice_from(start));
            }
        }
    }
    // no block was met: it is a declaration, or nothing kachi reads
    let Some(colon) = colon else {
        problems.push(problem(
            line,
            &format!("{}: not a declaration and not a rule", text.trim()),
            "write a declaration (property: value;) or a rule (selector { … })",
        ));
        return None;
    };
    Some(Item::Declaration {
        property: name,
        value: text[colon + 1..].trim().to_string(),
        line,
    })
}

// A file with an error gives that one error and no item: what follows a syntax error cannot
// be trusted, so nothing else of the file is read.
pub fn read_css(file: &str, src: &str) -> Result<Vec<Item>, Diag> {
    let mut problems = Vec::new();
    let mut items = Vec::new();
    check(&mut Parser::new(src), src, &mut problems);
    if problems.is_empty() {
        items = read_items(&mut Parser::new(src), &mut problems);
    }
    // the innermost thing left open is found first; without one, the first problem met
    let cause = problems.iter().find(|problem| problem.unclosed).or(problems.first());
    match cause {
        None => Ok(items),
        Some(cause) => Err(Diag::new(file, cause.line, "css-syntax", &cause.message, &cause.fix)),
    }
}

// a selector kachi reads: an element and the attributes it has, span[data-component="badge"]
pub struct Selector {
    pub element: String,
    // (name, value), in the order they are written; no value for [multiple]
    pub attributes: Vec<(String, Option<String>)>,
}

// None when the text is not written element[name="value"]… or element[name]…, with nothing else
pub fn read_selector(text: &str) -> Option<Selector> {
    let mut parser = Parser::new(text);
    let Ok(Token::Ident(element)) = parser.next_including_whitespace().cloned() else {
        return None;
    };
    let mut attributes = Vec::new();
    loop {
        match parser.next_including_whitespace().cloned() {
            Ok(Token::SquareBracketBlock) => {
                attributes.push(read_attribute(&mut parser)?);
            }
            // the end of the text
            Err(_) => break,
            Ok(_) => return None,
        }
    }
    Some(Selector {
        element: element.to_string(),
        attributes,
    })
}

// a selector split at its >: &[data-tone="danger"] > h2 -> ("&[data-tone=\"danger\"]", "h2")
// None without a >, or for a list of selectors: a comma makes several
pub fn split_child(text: &str) -> Option<(&str, &str)> {
    let mut parser = Parser::new(text);
    // where the text goes on after the first >
    let mut after = None;
    // cssparser skips what brackets and parentheses hold: :has(> a) has no > of its own here
    while let Ok(token) = parser.next_including_whitespace().cloned() {
        match token {
            Token::Comma => return None,
            Token::Delim('>') if after.is_none() => after = Some(parser.position().byte_index()),
            _ => {}
        }
    }
    let after = after?;
    // > is one byte long: what is before it stops one byte earlier
    Some((text[..after - 1].trim_end(), text[after..].trim_start()))
}

// an attribute asked of the component's element, in a selector nested in its rule:
// &[data-tone="info"] { … } styles the component whose tone is info
#[derive(Debug, PartialEq)]
pub struct Styled {
    pub attribute: String,
    // None for &[data-strong], which only asks for the attribute to be there
    pub value: Option<String>,
    // &:not([data-tone]): the style of the element without the attribute
    pub not: bool,
    // the line of the selector
    pub line: usize,
}

// after a [ : name or name="value", and nothing else in the brackets
fn read_attribute(parser: &mut Parser) -> Option<(String, Option<String>)> {
    let attribute = parser.parse_nested_block(|parser| -> Result<_, ParseError<()>> {
        let name = parser.expect_ident()?.to_string();
        if parser.is_exhausted() {
            return Ok((name, None));
        }
        parser.expect_delim('=')?;
        let value = parser.expect_string()?.to_string();
        Ok((name, Some(value)))
    });
    attribute.ok()
}

// after a token that opens ( : is there a [ in what it holds, however deep?
fn holds_brackets(parser: &mut Parser) -> bool {
    let mut found = false;
    let _ = parser.parse_nested_block(|parser| -> Result<(), ParseError<()>> {
        while let Ok(token) = parser.next().cloned() {
            if token == Token::SquareBracketBlock || (opens(&token) && holds_brackets(parser)) {
                found = true;
            }
        }
        Ok(())
    });
    found
}

// two things read_styled can find wrong, named here: the fix of the error depends on which it is
pub const NO_AMPERSAND: &str = "it does not start with &";
pub const OTHER_ELEMENT: &str = "it styles another element than the component's";

// The selector of a rule nested in a component's rule: & (the component's element) and what is
// asked of it, &[data-tone="info"]:hover; several can be separated by commas.
// Gives the attributes it asks for, or what kachi cannot read in it. line: where the selector is.
pub fn read_styled(text: &str, line: usize) -> Result<Vec<Styled>, &'static str> {
    let attribute_form = "an attribute is written [name] or [name=\"value\"]";
    let mut parser = Parser::new(text);
    let mut styled = Vec::new();
    loop {
        // each selector of the list starts with &
        parser.skip_whitespace();
        if parser.next_including_whitespace().cloned() != Ok(Token::Delim('&')) {
            return Err(NO_AMPERSAND);
        }
        loop {
            match parser.next_including_whitespace().cloned() {
                // the end of the text
                Err(_) => return Ok(styled),
                // the next selector of the list
                Ok(Token::Comma) => break,
                Ok(Token::SquareBracketBlock) => {
                    let (attribute, value) = read_attribute(&mut parser).ok_or(attribute_form)?;
                    styled.push(Styled { attribute, value, not: false, line });
                }
                Ok(Token::Colon) => {
                    // :hover, or a second colon: ::before
                    let mut token = parser.next_including_whitespace().cloned();
                    if token == Ok(Token::Colon) {
                        token = parser.next_including_whitespace().cloned();
                    }
                    match token {
                        Ok(Token::Ident(_)) => {}
                        // :not([data-tone]): one attribute, alone
                        Ok(Token::Function(name)) if name.eq_ignore_ascii_case("not") => {
                            let inside = parser.parse_nested_block(|parser| -> Result<_, ParseError<()>> {
                                parser.expect_square_bracket_block()?;
                                Ok(read_attribute(parser))
                            });
                            let (attribute, value) = inside
                                .ok()
                                .flatten()
                                .ok_or(":not() holds one attribute, alone: :not([data-tone])")?;
                            styled.push(Styled { attribute, value, not: true, line });
                        }
                        // :has(…), :nth-child(…): left to the browser, unless an attribute hides in it
                        Ok(Token::Function(_)) => {
                            if holds_brackets(&mut parser) {
                                return Err("an attribute inside (…): kachi reads it only as &[name], &[name=\"value\"] or &:not([name])");
                            }
                        }
                        _ => return Err("a colon is followed by a name: :hover, ::before"),
                    }
                }
                Ok(Token::WhiteSpace(_)) | Ok(Token::Delim('>' | '+' | '~')) => {
                    return Err(OTHER_ELEMENT);
                }
                Ok(_) => return Err("it is not & and what is asked of it"),
            }
        }
    }
}

// the var() of a value, however deep in its functions: names gets --space-sm for var(--space-sm)
// false when one of them is not written var(--name)
fn collect_vars(parser: &mut Parser, names: &mut Vec<String>) -> bool {
    let mut read = true;
    while let Ok(token) = parser.next().cloned() {
        if matches!(&token, Token::Function(name) if name.eq_ignore_ascii_case("var")) {
            // one name and the parenthesis closes: no fallback value
            let name = parser.parse_nested_block(|parser| -> Result<_, ParseError<()>> {
                Ok(parser.expect_ident()?.to_string())
            });
            match name {
                Ok(name) if name.starts_with("--") => names.push(name),
                _ => read = false,
            }
        } else if opens(&token) {
            let _ = parser.parse_nested_block(|parser| -> Result<(), ParseError<()>> {
                read = collect_vars(parser, names) && read;
                Ok(())
            });
        }
    }
    read
}

// the custom properties a value reads: calc(var(--space-sm) * 2) -> --space-sm
// None when a var() is not written var(--name)
pub fn read_vars(value: &str) -> Option<Vec<String>> {
    let mut names = Vec::new();
    if collect_vars(&mut Parser::new(value), &mut names) {
        Some(names)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // the items, and the lines of the errors found while reading
    fn read(src: &str) -> (Vec<Item>, Vec<usize>) {
        match read_css("a.css", src) {
            Ok(items) => (items, Vec::new()),
            Err(diag) => (Vec::new(), vec![diag.line]),
        }
    }

    // the items of a stylesheet that is one block, read without error
    fn block(src: &str) -> Vec<Item> {
        let (mut items, errors) = read(src);
        assert_eq!(errors.len(), 0);
        assert_eq!(items.len(), 1);
        match items.remove(0) {
            Item::Block { items, .. } => items,
            other => panic!("expected a block, got {other:?}"),
        }
    }

    // the (property, value) of the declarations among the items
    fn declarations(items: &[Item]) -> Vec<(&str, &str)> {
        let mut found = Vec::new();
        for item in items {
            if let Item::Declaration { property, value, .. } = item {
                found.push((property.as_str(), value.as_str()));
            }
        }
        found
    }

    #[test]
    fn reads_a_rule_and_its_declarations() {
        let (items, errors) = read("span[data-component=\"badge\"] {\n  color: red;\n  gap: 1px\n}\n");
        assert_eq!(errors.len(), 0);
        let Item::Block { prelude, line, items } = &items[0] else {
            panic!("expected a block");
        };
        assert_eq!(prelude, "span[data-component=\"badge\"]");
        assert_eq!(*line, 1);
        // the last declaration needs no semicolon
        assert_eq!(declarations(items), [("color", "red"), ("gap", "1px")]);
        let Item::Declaration { line, .. } = &items[1] else {
            panic!("expected a declaration");
        };
        assert_eq!(*line, 3);
    }

    #[test]
    fn reads_nested_rules_and_at_rules() {
        let items = block("a {\n  &[data-tone=\"info\"] { color: red; }\n  &:hover { color: blue }\n  @media (width < 600px) { gap: 1px; }\n}\n");
        let mut preludes = Vec::new();
        for item in &items {
            if let Item::Block { prelude, items, .. } = item {
                preludes.push(prelude.as_str());
                assert_eq!(declarations(items).len(), 1);
            }
        }
        assert_eq!(preludes, ["&[data-tone=\"info\"]", "&:hover", "@media (width < 600px)"]);
    }

    #[test]
    fn keeps_what_looks_like_an_end_inside_a_string_or_a_url() {
        let items = block("a {\n  background: url(data:image/png;base64,AAA=);\n  content: \"} ; /* no */ →\";\n  quotes: 'a\\'b' \"x\";\n}\n");
        assert_eq!(
            declarations(&items),
            [
                ("background", "url(data:image/png;base64,AAA=)"),
                ("content", "\"} ; /* no */ →\""),
                ("quotes", "'a\\'b' \"x\""),
            ]
        );
    }

    #[test]
    fn reads_a_value_on_several_lines() {
        let items = block("a {\n  grid-template-areas:\n    \"head head\"\n    \"side main\";\n  gap: 1px;\n}\n");
        let found = declarations(&items);
        assert_eq!(found[0].1, "\"head head\"\n    \"side main\"");
        assert_eq!(found[1], ("gap", "1px"));
    }

    #[test]
    fn reads_comments_with_their_lines() {
        let (items, errors) = read("/**\n * Été → doc.\n */\na {\n  /** @for gap */\n  --x: 1px;\n  color: /* was blue */ red;\n}\n");
        assert_eq!(errors.len(), 0);
        let Item::Comment { text, line } = &items[0] else {
            panic!("expected a comment");
        };
        assert_eq!(text, "*\n * Été → doc.\n ");
        assert_eq!(*line, 1);
        let Item::Block { items, .. } = &items[1] else {
            panic!("expected a block");
        };
        let Item::Comment { text, line } = &items[0] else {
            panic!("expected a comment");
        };
        assert_eq!(text, "* @for gap ");
        assert_eq!(*line, 5);
        // a comment inside a value is not an item, and not in the value
        assert_eq!(items.len(), 3);
        assert_eq!(declarations(items), [("--x", "1px"), ("color", "red")]);
    }

    #[test]
    fn reads_a_block_in_a_custom_property() {
        let items = block("a {\n  --x: { a: b };\n  --empty: ;\n  color: red;\n}\n");
        assert_eq!(
            declarations(&items),
            [("--x", "{ a: b }"), ("--empty", ""), ("color", "red")]
        );
    }

    #[test]
    fn reads_windows_line_ends() {
        let (items, errors) = read("a {\r\n  color: red;\r\n  gap: 1px;\r\n}\r\n");
        assert_eq!(errors.len(), 0);
        let Item::Block { items, .. } = &items[0] else {
            panic!("expected a block");
        };
        let Item::Declaration { line, .. } = &items[1] else {
            panic!("expected a declaration");
        };
        assert_eq!(*line, 3);
    }

    #[test]
    fn reports_what_is_not_closed() {
        // a block, a string, a comment, each left open
        assert_eq!(read("a {\n  color: red;\n").1, [1]);
        assert_eq!(read("a {\n  content: \"oops\n}\n").1, [2]);
        assert_eq!(read("a {\n  content: \"oops").1, [2]);
        assert_eq!(read("a { }\n/* oops").1, [2]);
        assert_eq!(read("a { color: red; }\n}\n").1, [2]);
    }

    #[test]
    fn reports_one_error_and_reads_nothing_else() {
        // the innermost thing left open: the block in the block, the parenthesis in the block
        assert_eq!(read("a {\n  b { color: red }").1, [1]);
        assert_eq!(read("a {\n  b {\n color: red").1, [2]);
        let (items, errors) = read("a { }\nb {\n  width: calc(1px + 2px;\n}");
        assert_eq!(errors, [3]);
        assert_eq!(items.len(), 0);
    }

    #[test]
    fn reads_what_parentheses_and_brackets_hold() {
        let (items, errors) = read("a:is(b, c)[x=\"{\"] {\n  width: calc((1px + 2px) * 2);\n  gap: 1px;\n}\n");
        assert_eq!(errors.len(), 0);
        let Item::Block { prelude, items, .. } = &items[0] else {
            panic!("expected a block");
        };
        assert_eq!(prelude, "a:is(b, c)[x=\"{\"]");
        assert_eq!(declarations(items), [("width", "calc((1px + 2px) * 2)"), ("gap", "1px")]);
    }

    #[test]
    fn reports_what_is_not_a_declaration_or_a_rule() {
        assert_eq!(read("a {\n  color red;\n}\n").1, [2]);
        // a property is one name
        assert_eq!(read("a {\n  color red: blue;\n}\n").1, [2]);
        assert_eq!(read("a {\n  [x]: blue;\n}\n").1, [2]);
        assert_eq!(read("@import \"a.css\";\n").1, [1]);
    }

    // (element, attributes) of a selector, None when kachi does not read it
    fn selector(text: &str) -> Option<(String, Vec<(String, Option<String>)>)> {
        read_selector(text).map(|selector| (selector.element, selector.attributes))
    }

    #[test]
    fn reads_an_element_and_its_attributes() {
        let pair = |name: &str, value: &str| (name.to_string(), Some(value.to_string()));
        assert_eq!(
            selector("span[data-component=\"badge\"]"),
            Some(("span".to_string(), vec![pair("data-component", "badge")]))
        );
        assert_eq!(
            selector("input[type=\"text\"][data-component='text-field']"),
            Some(("input".to_string(), vec![pair("type", "text"), pair("data-component", "text-field")]))
        );
        assert_eq!(selector("span"), Some(("span".to_string(), Vec::new())));
        // an attribute with no value
        assert_eq!(
            selector("select[multiple][data-component=\"select\"]"),
            Some(("select".to_string(), vec![("multiple".to_string(), None), pair("data-component", "select")]))
        );
    }

    #[test]
    fn reads_no_other_selector() {
        for text in [
            "[data-component=\"badge\"]",
            "span[data-component=badge]",
            "span[data-component=\"badge\" i]",
            "span[data-component^=\"badge\"]",
            "span [data-component=\"badge\"]",
            "span[data-component=\"badge\"]:hover",
            "span[data-component=\"badge\"], div",
            "div span[data-component=\"badge\"]",
            ".badge",
            "*[data-component=\"badge\"]",
        ] {
            assert!(selector(text).is_none(), "{text}");
        }
    }

    #[test]
    fn splits_a_selector_at_its_child() {
        assert_eq!(split_child("&[data-tone=\"danger\"] > h2[data-component=\"card-header\"]"), Some(("&[data-tone=\"danger\"]", "h2[data-component=\"card-header\"]")));
        assert_eq!(split_child("&:hover>h2"), Some(("&:hover", "h2")));
        // at the first one
        assert_eq!(split_child("& > a > b"), Some(("&", "a > b")));
        // not at one inside brackets, parentheses or a string
        assert_eq!(split_child("&:has(> a)"), None);
        assert_eq!(split_child("&[data-tone=\">\"]"), None);
        assert_eq!(split_child("&:hover"), None);
        // a list is several selectors
        assert_eq!(split_child("&[data-a] > h2, &[data-b] > h2"), None);
    }

    // the conditions of a nested selector, as (attribute, value, not)
    fn conditions(text: &str) -> Vec<(String, Option<String>, bool)> {
        let conditions = read_styled(text, 1).unwrap();
        conditions.into_iter().map(|c| (c.attribute, c.value, c.not)).collect()
    }

    #[test]
    fn reads_the_attributes_a_nested_selector_asks_for() {
        let tone = |value: &str| ("data-tone".to_string(), Some(value.to_string()), false);
        assert_eq!(conditions("&[data-tone=\"info\"]"), [tone("info")]);
        assert_eq!(conditions("&[data-strong]"), [("data-strong".to_string(), None, false)]);
        assert_eq!(conditions("&:not([data-tone])"), [("data-tone".to_string(), None, true)]);
        assert_eq!(
            conditions("&[data-tone=\"info\"]:hover,\n  &[data-tone='danger']::before"),
            [tone("info"), tone("danger")]
        );
    }

    #[test]
    fn reads_no_attribute_in_states_and_pseudo_elements() {
        for text in ["&", "&:hover", "&:focus-visible", "&::before", "&:has(:user-invalid)", "&:nth-child(2n + 1)", "&:hover, &:active"] {
            assert_eq!(conditions(text).len(), 0, "{text}");
        }
    }

    #[test]
    fn reads_no_other_nested_selector() {
        for text in [
            "[data-tone=\"info\"]",
            ":hover",
            "svg",
            "& svg",
            "& > svg",
            "&+ &",
            "&.active",
            "&#main",
            "&[data-tone=info]",
            "&[data-tone^=\"in\"]",
            "&[data-tone=\"info\" i]",
            "&:not([data-tone], [data-size])",
            "&:not(:hover)",
            "&:is([data-tone=\"info\"])",
            "&:has(> [data-strong])",
            "&:",
            "&:hover,",
            "&:hover , &:active",
        ] {
            assert!(read_styled(text, 1).is_err(), "{text}");
        }
    }

    #[test]
    fn reads_the_vars_of_a_value() {
        assert_eq!(read_vars("var(--space-sm)").unwrap(), ["--space-sm"]);
        assert_eq!(read_vars("1px solid VAR( --color-border )").unwrap(), ["--color-border"]);
        assert_eq!(
            read_vars("linear-gradient(to right, var(--a) calc(var(--b) * 1%), var(--c) 0)").unwrap(),
            ["--a", "--b", "--c"]
        );
        // not a var(): a string, a url, another function
        assert_eq!(read_vars("\"var(--a)\" url(var(--b)) env(--c) 8px").unwrap().len(), 0);
    }

    #[test]
    fn reads_no_other_var() {
        for value in ["var(--a, 8px)", "var(--a,)", "var()", "var(a)", "var(--a --b)", "calc(var(--a, 1px) * 2)"] {
            assert!(read_vars(value).is_none(), "{value}");
        }
    }
}
