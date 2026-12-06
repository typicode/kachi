// A var() in a component reads a token of tokens.css, in a property the token is for.

use crate::component::{Component, Var};
use crate::diag::Diag;
use crate::suggest::did_you_mean;
use crate::tokens::Token;

// the errors are added to diags
pub fn check_vars(component: &Component, tokens: &[Token], diags: &mut Vec<Diag>) {
    for var in &component.vars {
        // a @value's property, or one the component registers itself, is not a token
        let value = component.values.iter().any(|value| value.property == var.name);
        let registered = component.registered.iter().any(|registered| registered.name == var.name);
        if value || registered {
            continue;
        }
        check_var(&component.file, var, tokens, diags);
    }
}

// a var() read in this file: its token exists, and is for the property that reads it
pub fn check_var(file: &str, var: &Var, tokens: &[Token], diags: &mut Vec<Diag>) {
    let name = &var.name;
    let property = &var.property;
    let Some(token) = tokens.iter().find(|token| token.name == *name) else {
        let names: Vec<&str> = tokens.iter().map(|token| token.name.as_str()).collect();
        let fix = match did_you_mean(name, &names) {
            Some(near) => format!("did you mean {near}? otherwise add {name} to tokens.css"),
            None => format!("add {name} to tokens.css, or use one of its tokens"),
        };
        diags.push(Diag::new(
            file,
            var.line,
            "unknown-token",
            &format!("var({name}): no such token"),
            &fix,
        ));
        return;
    };
    if !token.properties.contains(property) {
        // the tokens that are for this property
        let fitting: Vec<&str> = tokens
            .iter()
            .filter(|token| token.properties.contains(property))
            .map(|token| token.name.as_str())
            .collect();
        let add = format!("add {property} to the @for above {name} in tokens.css");
        let fix = if fitting.is_empty() {
            add
        } else {
            format!("use a token for {property}: {}; or {add}", fitting.join(", "))
        };
        diags.push(Diag::new(
            file,
            var.line,
            "token-not-for",
            &format!("{property}: {name} is for {}, not {property}", token.properties.join(", ")),
            &fix,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::parse_component;
    use crate::tokens::parse_tokens;

    // the errors of components/Card.css about its var(), from what its file holds beside the comment
    fn check(css: &str) -> Vec<Diag> {
        let mut diags = Vec::new();
        let tokens = parse_tokens(
            ":root {\n  /** @for padding, gap */\n  --space-sm: 8px;\n  --space-md: 12px;\n  /** @for color */\n  --color-fg: black;\n}\n",
            &mut diags,
        );
        let component = parse_component("components/Card.css", css, &mut diags);
        assert_eq!(diags.len(), 0);
        check_vars(&component, &tokens, &mut diags);
        diags
    }

    fn rule(declarations: &str) -> String {
        format!("section[data-component=\"Card\"] {{\n  {declarations}\n}}\n")
    }

    #[test]
    fn accepts_a_token_in_a_property_it_is_for() {
        let css = rule("padding: var(--space-sm) var(--space-md);\n  &:hover { color: var(--color-fg); gap: calc(var(--space-sm) * 2); }");
        assert_eq!(check(&css).len(), 0);
    }

    #[test]
    fn accepts_the_property_of_a_value() {
        let css = format!("/**\n * @value progress number\n */\n{}", rule("inline-size: calc(var(--progress) * 1%);"));
        assert_eq!(check(&css).len(), 0);
    }

    #[test]
    fn accepts_a_property_registered_in_the_file() {
        let css = format!("@property --progress {{\n  syntax: \"<number>\";\n}}\n{}", rule("inline-size: calc(var(--progress) * 1%);"));
        assert_eq!(check(&css).len(), 0);
    }

    #[test]
    fn reports_a_var_that_is_no_token() {
        let diags = check(&rule("padding: var(--space-sn);\n  gap: var(--progress);"));
        assert_eq!(diags.len(), 2);
        assert_eq!(diags[0].code, "unknown-token");
        assert_eq!(diags[0].line, 2);
        assert!(diags[0].fix.starts_with("did you mean --space-sm?"));
        assert_eq!(diags[1].code, "unknown-token");
    }

    #[test]
    fn reports_a_token_in_a_property_it_is_not_for() {
        let diags = check(&rule("color: var(--color-fg);\n  padding: var(--color-fg);\n  margin: var(--space-sm);"));
        assert_eq!(diags.len(), 2);
        assert_eq!(diags[0].code, "token-not-for");
        assert_eq!(diags[0].line, 3);
        assert_eq!(diags[0].fix, "use a token for padding: --space-sm, --space-md; or add padding to the @for above --color-fg in tokens.css");
        assert_eq!(diags[1].fix, "add margin to the @for above --space-sm in tokens.css");
    }
}
