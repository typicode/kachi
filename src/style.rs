// The doc comment and the CSS of a component say the same thing: what is declared is styled,
// and what is styled is declared.

use crate::component::Component;
use crate::css::Styled;
use crate::diag::Diag;
use crate::suggest::did_you_mean;

// the attribute as the selector writes it: [data-tone="info"], [data-strong]
fn written(styled: &Styled) -> String {
    match &styled.value {
        Some(value) => format!("[{}=\"{value}\"]", styled.attribute),
        None => format!("[{}]", styled.attribute),
    }
}

// &[data-tone="info"], &[aria-selected="true"], &[open]: an attribute the CSS styles is declared
// as an @attr, and styled as its type allows. One error at most, or none.
fn check_styled(component: &Component, styled: &Styled) -> Option<Diag> {
    let name = &styled.attribute;
    let text = written(styled);
    // a file can hold several components, a host and its parts: the errors name the one they are about
    let owner = &component.label;
    let error = |code: &'static str, message: String, fix: String| {
        Some(Diag::new(&component.file, styled.line, code, &message, &fix))
    };
    // fixed in the selector: the same on every instance, so the rule always applies, or never
    if component.fixed.iter().any(|fixed| fixed.name == *name) {
        return error(
            "wrong-style",
            format!("{text}: {name} is fixed in the selector of {owner}, the same on every instance"),
            "write its declarations in the rule itself, or remove the rule; another value is another component".to_string(),
        );
    }
    let Some(attr) = component.attrs.iter().find(|attr| attr.name == *name) else {
        let declare = match (&styled.value, name.starts_with("data-")) {
            (Some(value), _) => format!("@attr {name} {value}|…"),
            // a data-* attribute without values is there or not
            (None, true) => format!("@attr {name} boolean"),
            // the browser's: there or not (open), or there with a value (href)
            (None, false) => format!("@attr {name} boolean if it is there or not, @attr {name}? string if it has a value"),
        };
        // the attributes that are declared, to catch a typo
        let declared: Vec<&str> = component.attrs.iter().map(|attr| attr.name.as_str()).collect();
        let fix = match did_you_mean(name, &declared) {
            Some(near) => format!("did you mean {near}? otherwise declare it in the doc comment of {owner}: {declare}"),
            None => format!("declare it in the doc comment of {owner}: {declare}"),
        };
        return error("undeclared-style", format!("{text}: no attribute {name} in the doc comment of {owner}"), fix);
    };
    let kind = attr.kind.as_str();
    let optional = if attr.optional { "?" } else { "" };
    match (kind, &styled.value) {
        // there or not: &[data-strong], &:not([open])
        ("boolean", None) => None,
        ("boolean", Some(value)) => error(
            "wrong-style",
            format!("{text}: {name} is boolean, there or not"),
            format!("write [{name}] alone; for values, declare them: @attr {name} {value}|…"),
        ),
        // any text, any number: there is no value to style
        ("string" | "number", Some(value)) => error(
            "wrong-style",
            format!("{text}: {name} is a {kind}, with any value"),
            format!("to style a value, declare the values it can have: @attr {name}{optional} {value}|…"),
        ),
        // a set of values: the one that is styled is one of them
        (values, Some(value)) if values.split('|').any(|known| known == value) => None,
        (values, Some(value)) => {
            let known: Vec<&str> = values.split('|').collect();
            let add = format!("add it: @attr {name}{optional} {values}|{value}");
            let fix = match did_you_mean(value, &known) {
                Some(near) => format!("did you mean \"{near}\"? otherwise {add}"),
                None => add,
            };
            error("unknown-value", format!("{text}: {name} has no value {value} ({values})"), fix)
        }
        // &:not([data-tone]): the element without the attribute
        (_, None) if styled.not && !attr.optional => error(
            "wrong-style",
            format!("&:not({text}): {name} is required, so this rule never applies"),
            format!("make it optional, this rule being its look when it is not given: @attr {name}? {kind}; or remove the rule"),
        ),
        // &[data-tone]: any of its values
        (values, None) if !styled.not && kind != "string" && kind != "number" => error(
            "wrong-style",
            format!("{text} without a value: {name} has values ({values})"),
            format!(
                "write a value: [{name}=\"{}\"]; the element without it is &:not([{name}]); an attribute that is there or not is boolean: @attr {name} boolean",
                values.split('|').next().unwrap_or_default()
            ),
        ),
        // &[href], &:not([title]): the element that has it, or not
        (_, None) => None,
    }
}

// the errors are added to diags
pub fn check_styles(component: &Component, diags: &mut Vec<Diag>) {
    let file = &component.file;
    let owner = &component.label;
    // what is styled is declared
    for styled in &component.styled {
        if let Some(diag) = check_styled(component, styled) {
            diags.push(diag);
        }
    }
    // what is declared is styled, when it is a data-* attribute: it is there for the style.
    // An attribute of the browser (href) can have none.
    for attr in &component.attrs {
        if !attr.is_data() {
            continue;
        }
        let name = &attr.name;
        if attr.kind == "boolean" {
            // &:not([data-strong]) styles it too: the look without it
            if !component.styled.iter().any(|styled| styled.attribute == *name) {
                let fix = format!("add &[{name}] {{ … }} in the rule of {owner}, or remove the line");
                diags.push(Diag::new(file, attr.line, "unstyled", &format!("@attr {name}: no style for it"), &fix));
            }
            continue;
        }
        let mut missing: Vec<&str> = Vec::new();
        for value in attr.values() {
            // &:not([data-tone="info"]) is the style of the others, not of info
            let styled = component
                .styled
                .iter()
                .any(|styled| !styled.not && styled.attribute == *name && styled.value.as_deref() == Some(value));
            if !styled {
                missing.push(value);
            }
        }
        if let Some(first) = missing.first() {
            let fix = format!("add &[{name}=\"{first}\"] {{ … }} in the rule of {owner}, or remove the value");
            diags.push(Diag::new(file, attr.line, "unstyled", &format!("@attr {name}: no style for {}", missing.join(", ")), &fix));
        }
    }
    // an attribute fixed in the selector is on every instance: it cannot also be given
    for attr in &component.attrs {
        if let Some(fixed) = component.fixed.iter().find(|fixed| fixed.name == attr.name) {
            // as the selector writes it: [type="checkbox"], or [multiple]
            let written = match &fixed.value {
                Some(value) => format!("[{}=\"{value}\"]", fixed.name),
                None => format!("[{}]", fixed.name),
            };
            let fix = "remove the line, or take the attribute out of the selector; another value is another component";
            diags.push(Diag::new(file, attr.line, "fixed-attr", &format!("@attr {}: fixed in the selector, {written}", attr.name), fix));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::parse_component;

    // the codes of the errors of components/card.css, from its tags and what its rule holds
    fn check(tags: &str, styles: &str) -> Vec<&'static str> {
        check_rule("section[data-component=\"card\"]", tags, styles)
    }

    fn check_rule(selector: &str, tags: &str, styles: &str) -> Vec<&'static str> {
        let src = format!("/**\n{tags}\n */\n{selector} {{\n{styles}\n}}\n");
        let mut diags = Vec::new();
        let component = parse_component("components/card.css", &src, &mut diags);
        assert_eq!(diags.len(), 0);
        check_styles(&component, &mut diags);
        diags.iter().map(|diag| diag.code).collect()
    }

    // the same, for one tag and one nested rule
    fn one(tags: &str, selector: &str) -> Vec<&'static str> {
        check(tags, &format!("{selector} {{ gap: 0; }}"))
    }

    #[test]
    fn accepts_what_is_declared_and_styled() {
        let tags = " * @attr data-tone info|danger\n * @attr data-size? sm|lg\n * @attr data-full-width boolean\n * @attr id string\n * @attr aria-selected true|false";
        let styles = "&[data-tone=\"info\"], &[data-tone=\"danger\"] { gap: 0; }\n&:not([data-size]) { gap: 0; }\n&[data-size=\"sm\"] { gap: 0; }\n&[data-size=\"lg\"]:not([data-tone=\"info\"]) { gap: 0; }\n&[data-full-width] { gap: 0; }\n&[aria-selected=\"true\"]:hover { gap: 0; }";
        assert_eq!(check(tags, styles).len(), 0);
    }

    #[test]
    fn accepts_an_attribute_styled_as_its_type_allows() {
        let tags = " * @attr aria-selected true|false\n * @attr open boolean\n * @attr title? string\n * @attr loading? lazy|eager";
        let styles = "&[aria-selected=\"true\"] { gap: 0; }\n&:not([aria-selected=\"false\"]) { gap: 0; }\n&[open] { gap: 0; }\n&:not([open]) { gap: 0; }\n&[title] { gap: 0; }\n&:not([title]) { gap: 0; }\n&:not([loading]) { gap: 0; }";
        assert_eq!(check(tags, styles).len(), 0);
    }

    #[test]
    fn reports_a_style_that_is_not_declared() {
        assert_eq!(one("", "&[data-tone=\"info\"]"), ["undeclared-style"]);
        assert_eq!(one("", "&[data-strong]"), ["undeclared-style"]);
        assert_eq!(one("", "&:not([data-strong])"), ["undeclared-style"]);
        // an attribute of the browser as well
        assert_eq!(one("", "&[aria-selected=\"true\"]"), ["undeclared-style"]);
        assert_eq!(one("", "&[open]"), ["undeclared-style"]);
        assert_eq!(one(" * @attr aria-selected true|false", "&[aria-selectd=\"true\"]"), ["undeclared-style"]);
    }

    #[test]
    fn says_how_to_declare_a_style() {
        let fix = |selector: &str| {
            let src = format!("section[data-component=\"card\"] {{\n{selector} {{ gap: 0; }}\n}}\n");
            let mut diags = Vec::new();
            let component = parse_component("components/card.css", &src, &mut diags);
            check_styles(&component, &mut diags);
            diags[0].fix.clone()
        };
        assert_eq!(fix("&[data-tone=\"info\"]"), "declare it in the doc comment of card: @attr data-tone info|…");
        assert_eq!(fix("&[data-strong]"), "declare it in the doc comment of card: @attr data-strong boolean");
        // with no value, kachi cannot tell open from href
        assert_eq!(fix("&[href]"), "declare it in the doc comment of card: @attr href boolean if it is there or not, @attr href? string if it has a value");
    }

    #[test]
    fn reports_a_value_the_attribute_does_not_have() {
        let tags = " * @attr data-tone info|danger";
        let styles = "&[data-tone=\"info\"] { gap: 0; }\n&[data-tone=\"danger\"] { gap: 0; }\n&[data-tone=\"dangr\"] { gap: 0; }";
        assert_eq!(check(tags, styles), ["unknown-value"]);
        assert_eq!(one(" * @attr aria-selected true|false", "&[aria-selected=\"yes\"]"), ["unknown-value"]);
    }

    #[test]
    fn reports_a_style_that_does_not_fit_what_is_declared() {
        let both = "&[data-tone=\"info\"], &[data-tone=\"danger\"] { gap: 0; }\n&[data-strong] { gap: 0; }\n";
        let tags = " * @attr data-tone info|danger\n * @attr data-strong boolean";
        // a set without a value, a :not() on a required attribute, a boolean with a value
        assert_eq!(check(tags, &format!("{both}&[data-tone] {{ gap: 0; }}")), ["wrong-style"]);
        assert_eq!(check(tags, &format!("{both}&:not([data-tone]) {{ gap: 0; }}")), ["wrong-style"]);
        assert_eq!(check(tags, &format!("{both}&[data-strong=\"yes\"] {{ gap: 0; }}")), ["wrong-style"]);
        // the same for an attribute of the browser
        assert_eq!(one(" * @attr loading lazy|eager", "&[loading]"), ["wrong-style"]);
        assert_eq!(one(" * @attr loading lazy|eager", "&:not([loading])"), ["wrong-style"]);
        assert_eq!(one(" * @attr title string", "&:not([title])"), ["wrong-style"]);
        assert_eq!(one(" * @attr open boolean", "&[open=\"true\"]"), ["wrong-style"]);
        // a string or a number has any value: none to style
        assert_eq!(one(" * @attr target string", "&[target=\"_blank\"]"), ["wrong-style"]);
        assert_eq!(one(" * @attr tabindex number", "&[tabindex=\"0\"]"), ["wrong-style"]);
    }

    #[test]
    fn reports_a_data_attribute_declared_and_not_styled() {
        let tags = " * @attr data-tone info|danger\n * @attr data-strong boolean";
        assert_eq!(check(tags, ""), ["unstyled", "unstyled"]);
        // a :not() does not style the value it names, but it styles a boolean
        let styles = "&[data-tone=\"info\"] { gap: 0; }\n&:not([data-tone=\"danger\"]) { gap: 0; }\n&:not([data-strong]) { gap: 0; }";
        assert_eq!(check(tags, styles), ["unstyled"]);
        // an attribute of the browser does not have to be styled
        assert_eq!(check(" * @attr href string\n * @attr open boolean\n * @attr loading lazy|eager", "").len(), 0);
    }

    #[test]
    fn reports_a_fixed_attribute_styled_in_the_rule() {
        let selector = "input[type=\"checkbox\"][data-component=\"card\"]";
        // always, or never: either way the rule says nothing
        assert_eq!(check_rule(selector, "", "&[type=\"checkbox\"] { gap: 0; }"), ["wrong-style"]);
        assert_eq!(check_rule(selector, "", "&[type=\"text\"] { gap: 0; }"), ["wrong-style"]);
        assert_eq!(check_rule("select[multiple][data-component=\"card\"]", "", "&[multiple] { gap: 0; }"), ["wrong-style"]);
    }

    #[test]
    fn reports_an_attr_fixed_in_the_selector() {
        let selector = "input[type=\"checkbox\"][data-component=\"card\"]";
        assert_eq!(check_rule(selector, " * @attr type string", ""), ["fixed-attr"]);
        assert_eq!(check_rule(selector, " * @attr name string", "").len(), 0);
        // fixed with no value
        assert_eq!(check_rule("select[multiple][data-component=\"card\"]", " * @attr multiple boolean", ""), ["fixed-attr"]);
    }
}
