// The doc comment and the CSS of a component say the same thing: what is declared is styled,
// and what is styled is declared.

use crate::component::{Component, Styled};
use crate::diag::Diag;
use crate::suggest::did_you_mean;

// fullWidth -> data-full-width: the attribute a variant or a flag is written as
fn attribute_of(name: &str) -> String {
    let mut attribute = String::from("data-");
    for letter in name.chars() {
        if letter.is_ascii_uppercase() {
            attribute.push('-');
        }
        attribute.push(letter.to_ascii_lowercase());
    }
    attribute
}

// full-width -> fullWidth: the name a data-* attribute would be declared with
fn name_of(short: &str) -> String {
    let mut name = String::new();
    for (index, part) in short.split('-').enumerate() {
        let mut letters = part.chars();
        match letters.next() {
            // the parts after the first start with a capital
            Some(first) if index > 0 => name.push(first.to_ascii_uppercase()),
            Some(first) => name.push(first),
            None => {}
        }
        name.push_str(letters.as_str());
    }
    name
}

// the attribute as the selector writes it: [data-tone="info"], [data-strong]
fn written(styled: &Styled) -> String {
    match &styled.value {
        Some(value) => format!("[{}=\"{value}\"]", styled.attribute),
        None => format!("[{}]", styled.attribute),
    }
}

// the errors are added to diags
pub fn check_styles(component: &Component, diags: &mut Vec<Diag>) {
    let mut error = |line: usize, code: &'static str, message: String, fix: String| {
        diags.push(Diag {
            file: component.file.clone(),
            line,
            code,
            message,
            fix,
        });
    };
    // what is styled is declared
    for styled in &component.styled {
        // data-* attributes are the component's own; the others (aria-selected, open) are not checked
        let Some(short) = styled.attribute.strip_prefix("data-") else {
            continue;
        };
        let text = written(styled);
        let attribute = &styled.attribute;
        let variant = component.variants.iter().find(|variant| attribute_of(&variant.name) == *attribute);
        let flag = component.flags.iter().find(|flag| attribute_of(&flag.name) == *attribute);
        if let Some(variant) = variant {
            let name = &variant.name;
            let values = variant.values.join("|");
            let optional = if variant.optional { "?" } else { "" };
            match &styled.value {
                Some(value) if variant.values.contains(value) => {}
                Some(value) => {
                    let known: Vec<&str> = variant.values.iter().map(|value| value.as_str()).collect();
                    let add = format!("add it: @variant {name}{optional} {values}|{value}");
                    let fix = match did_you_mean(value, &known) {
                        Some(near) => format!("did you mean \"{near}\"? otherwise {add}"),
                        None => add,
                    };
                    error(styled.line, "unknown-value", format!("{text}: {name} has no value {value} ({values})"), fix);
                }
                // &[data-tone]: any value
                None if !styled.not => error(
                    styled.line,
                    "wrong-style",
                    format!("{text} without a value: {name} is a variant ({values})"),
                    format!("write a value: [{attribute}=\"{}\"]; the element without it is &:not([{attribute}]); or make it a flag: @flag {name}", variant.values[0]),
                ),
                // &:not([data-tone])
                None if !variant.optional => error(
                    styled.line,
                    "wrong-style",
                    format!("&:not({text}): {name} is required, so this rule never applies"),
                    format!("make it optional, this rule being its look when it is not given: @variant {name}? {values}; or remove the rule"),
                ),
                None => {}
            }
        } else if flag.is_some() {
            if let Some(value) = &styled.value {
                let name = name_of(short);
                error(
                    styled.line,
                    "wrong-style",
                    format!("{text}: {name} is a flag, there or not"),
                    format!("write [{attribute}] alone; for values, make it a variant: @variant {name} {value}|…"),
                );
            }
        } else {
            let name = name_of(short);
            let declare = match &styled.value {
                Some(value) => format!("declare it in the doc comment: @variant {name} {value}|…"),
                None => format!("declare it in the doc comment: @flag {name}"),
            };
            // the attributes of what is declared, to catch a typo
            let mut declared: Vec<String> = Vec::new();
            for variant in &component.variants {
                declared.push(attribute_of(&variant.name));
            }
            for flag in &component.flags {
                declared.push(attribute_of(&flag.name));
            }
            let declared: Vec<&str> = declared.iter().map(|attribute| attribute.as_str()).collect();
            let fix = match did_you_mean(attribute, &declared) {
                Some(near) => format!("did you mean {near}? otherwise {declare}"),
                None => declare,
            };
            error(
                styled.line,
                "undeclared-style",
                format!("{text}: no variant or flag {name} in the doc comment"),
                fix,
            );
        }
    }
    // what is declared is styled
    for variant in &component.variants {
        let attribute = attribute_of(&variant.name);
        let mut missing: Vec<&str> = Vec::new();
        for value in &variant.values {
            // &:not([data-tone="info"]) is the style of the others, not of info
            let styled = component
                .styled
                .iter()
                .any(|styled| !styled.not && styled.attribute == attribute && styled.value.as_ref() == Some(value));
            if !styled {
                missing.push(value);
            }
        }
        if let Some(first) = missing.first() {
            error(
                variant.line,
                "unstyled",
                format!("@variant {}: no style for {}", variant.name, missing.join(", ")),
                format!("add &[{attribute}=\"{first}\"] {{ … }} in the rule, or remove the value"),
            );
        }
    }
    for flag in &component.flags {
        let attribute = attribute_of(&flag.name);
        if !component.styled.iter().any(|styled| styled.attribute == attribute) {
            error(
                flag.line,
                "unstyled",
                format!("@flag {}: no style for it", flag.name),
                format!("add &[{attribute}] {{ … }} in the rule, or remove the line"),
            );
        }
    }
    // an attribute fixed in the selector is on every instance: it cannot also be given
    for attr in &component.attrs {
        if let Some(fixed) = component.fixed.iter().find(|fixed| fixed.name == attr.name) {
            error(
                attr.line,
                "fixed-attr",
                format!("@attr {}: fixed in the selector, [{}=\"{}\"]", attr.name, fixed.name, fixed.value),
                "remove the line, or take the attribute out of the selector; another value is another component".to_string(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::parse_component;

    // the codes of the errors of components/Card.css, from its tags and what its rule holds
    fn check(tags: &str, styles: &str) -> Vec<&'static str> {
        check_rule("section[data-component=\"Card\"]", tags, styles)
    }

    fn check_rule(selector: &str, tags: &str, styles: &str) -> Vec<&'static str> {
        let src = format!("/**\n{tags}\n */\n{selector} {{\n{styles}\n}}\n");
        let mut diags = Vec::new();
        let component = parse_component("components/Card.css", &src, &mut diags);
        assert_eq!(diags.len(), 0);
        check_styles(&component, &mut diags);
        diags.iter().map(|diag| diag.code).collect()
    }

    #[test]
    fn writes_a_name_as_an_attribute_and_back() {
        assert_eq!(attribute_of("tone"), "data-tone");
        assert_eq!(attribute_of("fullWidth"), "data-full-width");
        assert_eq!(name_of("tone"), "tone");
        assert_eq!(name_of("full-width"), "fullWidth");
    }

    #[test]
    fn accepts_what_is_declared_and_styled() {
        let tags = " * @variant tone info|danger\n * @variant size? sm|lg\n * @flag fullWidth\n * @attr id string";
        let styles = "&[data-tone=\"info\"], &[data-tone=\"danger\"] { gap: 0; }\n&:not([data-size]) { gap: 0; }\n&[data-size=\"sm\"] { gap: 0; }\n&[data-size=\"lg\"]:not([data-tone=\"info\"]) { gap: 0; }\n&[data-full-width] { gap: 0; }\n&[aria-selected=\"true\"]:hover { gap: 0; }";
        assert_eq!(check(tags, styles).len(), 0);
    }

    #[test]
    fn reports_a_style_that_is_not_declared() {
        assert_eq!(check("", "&[data-tone=\"info\"] { gap: 0; }"), ["undeclared-style"]);
        assert_eq!(check("", "&[data-strong] { gap: 0; }"), ["undeclared-style"]);
        assert_eq!(check("", "&:not([data-strong]) { gap: 0; }"), ["undeclared-style"]);
    }

    #[test]
    fn reports_a_value_the_variant_does_not_have() {
        let tags = " * @variant tone info|danger";
        let styles = "&[data-tone=\"info\"] { gap: 0; }\n&[data-tone=\"danger\"] { gap: 0; }\n&[data-tone=\"dangr\"] { gap: 0; }";
        assert_eq!(check(tags, styles), ["unknown-value"]);
    }

    #[test]
    fn reports_a_style_that_does_not_fit_what_is_declared() {
        let both = "&[data-tone=\"info\"] { gap: 0; }\n&[data-strong] { gap: 0; }\n";
        let tags = " * @variant tone info\n * @flag strong";
        // a variant without a value, a :not() on a required variant, a flag with a value
        assert_eq!(check(tags, &format!("{both}&[data-tone] {{ gap: 0; }}")), ["wrong-style"]);
        assert_eq!(check(tags, &format!("{both}&:not([data-tone]) {{ gap: 0; }}")), ["wrong-style"]);
        assert_eq!(check(tags, &format!("{both}&[data-strong=\"yes\"] {{ gap: 0; }}")), ["wrong-style"]);
    }

    #[test]
    fn reports_what_is_declared_and_not_styled() {
        let tags = " * @variant tone info|danger\n * @flag strong";
        assert_eq!(check(tags, ""), ["unstyled", "unstyled"]);
        // a :not() does not style the value it names, but it styles a flag
        let styles = "&[data-tone=\"info\"] { gap: 0; }\n&:not([data-tone=\"danger\"]) { gap: 0; }\n&:not([data-strong]) { gap: 0; }";
        assert_eq!(check(tags, styles), ["unstyled"]);
    }

    #[test]
    fn reports_an_attr_fixed_in_the_selector() {
        let selector = "input[type=\"checkbox\"][data-component=\"Card\"]";
        assert_eq!(check_rule(selector, " * @attr type string", ""), ["fixed-attr"]);
        assert_eq!(check_rule(selector, " * @attr name string", "").len(), 0);
    }
}
