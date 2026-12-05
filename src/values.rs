// A @value and the @property that carries it say the same thing, and a registered property
// has one owner: its name is global to the page.

use crate::component::Component;
use crate::diag::Diag;
use crate::tokens::Token;

// the syntaxes of a @property that hold a number
const NUMBERS: [&str; 2] = ["<number>", "<integer>"];

// the errors are added to diags
pub fn check_values(component: &Component, tokens: &[Token], diags: &mut Vec<Diag>) {
    let mut error = |line: usize, code: &'static str, message: String, fix: String| {
        diags.push(Diag::new(&component.file, line, code, &message, &fix));
    };
    for value in &component.values {
        let name = &value.name;
        let property = &value.property;
        // a token of that name would be read in its place
        if tokens.iter().any(|token| token.name == *property) {
            error(
                value.line,
                "duplicate-name",
                format!("@value {name}: {property} is a token of tokens.css"),
                "rename the value: its property and the tokens share their names".to_string(),
            );
            continue;
        }
        let Some(registered) = component.registered.iter().find(|registered| registered.name == *property) else {
            error(
                value.line,
                "unregistered-value",
                format!("@value {name}: no @property {property} beside the rule"),
                format!("add after the rule: @property {property} {{ syntax: \"<number>\"; inherits: true; initial-value: 0; }}"),
            );
            continue;
        };
        if !NUMBERS.contains(&registered.syntax.as_str()) {
            error(
                registered.line,
                "wrong-syntax",
                format!("@property {property}: its syntax is \"{}\", and @value {name} is a number", registered.syntax),
                "write syntax: \"<number>\" (or \"<integer>\")".to_string(),
            );
        }
        // a value nothing reads changes nothing
        if !component.vars.iter().any(|var| var.name == *property) {
            error(
                value.line,
                "unstyled",
                format!("@value {name}: no var({property}) in the rule"),
                format!("read it in a declaration: calc(var({property}) * 1%), or remove the line"),
            );
        }
    }
}

// a @property is registered for the whole page: two components cannot both register a name
pub fn check_registered(components: &[Component], diags: &mut Vec<Diag>) {
    // the properties seen so far, with the component that registered each
    let mut seen: Vec<(&str, &str)> = Vec::new();
    for component in components {
        for registered in &component.registered {
            match seen.iter().find(|(name, _)| *name == registered.name) {
                Some((_, owner)) => diags.push(Diag::new(
                    &component.file,
                    registered.line,
                    "duplicate-name",
                    &format!("@property {}: already registered by {owner}", registered.name),
                    "rename one of them: a @property is registered for the whole page, and the last one read would win",
                )),
                None => seen.push((&registered.name, &component.name)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::parse_component;
    use crate::tokens::parse_tokens;

    // the codes of the errors of a ProgressBar with this doc line and this CSS after its rule
    fn codes(tag: &str, rule: &str, after: &str) -> Vec<&'static str> {
        let mut diags = Vec::new();
        let tokens = parse_tokens(":root {\n  /** @for gap */\n  --space-sm: 8px;\n}\n", &mut diags);
        let src = format!("/**\n * {tag}\n */\ndiv[data-component=\"ProgressBar\"] {{\n  {rule}\n}}\n{after}\n");
        let component = parse_component("components/ProgressBar.css", &src, &mut diags);
        assert_eq!(diags.len(), 0);
        check_values(&component, &tokens, &mut diags);
        diags.iter().map(|diag| diag.code).collect()
    }

    const READ: &str = "inline-size: calc(var(--progress) * 1%);";
    const NUMBER: &str = "@property --progress { syntax: \"<number>\"; inherits: true; initial-value: 0; }";

    #[test]
    fn accepts_a_value_registered_as_a_number_and_read() {
        assert_eq!(codes("@value progress number", READ, NUMBER).len(), 0);
        assert_eq!(codes("@value progress? number", READ, "@property --progress { syntax: '<integer>'; inherits: false; initial-value: 0; }").len(), 0);
        // a @property without a @value is the component's own
        assert_eq!(codes("@flag strong", "&[data-strong] { gap: 0; }", NUMBER).len(), 0);
    }

    #[test]
    fn refuses_a_value_that_is_not_registered_not_a_number_or_not_read() {
        assert_eq!(codes("@value progress number", "gap: 0;", ""), ["unregistered-value"]);
        assert_eq!(codes("@value progress number", READ, "@property --progress { syntax: \"<length>\"; inherits: true; initial-value: 0px; }"), ["wrong-syntax"]);
        assert_eq!(codes("@value progress number", "gap: 0;", NUMBER), ["unstyled"]);
        assert_eq!(codes("@value spaceSm number", "gap: var(--space-sm);", ""), ["duplicate-name"]);
    }

    #[test]
    fn refuses_a_property_registered_by_two_components() {
        let mut diags = Vec::new();
        let source = |name: &str| format!("div[data-component=\"{name}\"] {{\n  gap: 0;\n}}\n{NUMBER}\n");
        let components = [
            parse_component("components/Meter.css", &source("Meter"), &mut diags),
            parse_component("components/ProgressBar.css", &source("ProgressBar"), &mut diags),
        ];
        assert_eq!(diags.len(), 0);
        check_registered(&components, &mut diags);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].file, "components/ProgressBar.css");
        assert_eq!(diags[0].line, 4);
        assert_eq!(diags[0].message, "@property --progress: already registered by Meter");
    }
}
