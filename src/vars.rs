// A @var is read by the CSS, and is no token.

use crate::component::Component;
use crate::diag::Diag;
use crate::tokens::Token;

// the errors are added to diags
pub fn check_vars(component: &Component, tokens: &[Token], diags: &mut Vec<Diag>) {
    let mut error = |line: usize, code: &'static str, message: String, fix: String| {
        diags.push(Diag::new(&component.file, line, code, &message, &fix));
    };
    for var in &component.vars {
        let name = &var.name;
        let property = &var.property;
        // a token of that name would be read in its place
        if tokens.iter().any(|token| token.name == *property) {
            error(
                var.line,
                "duplicate",
                format!("@var {name}: {property} is a token of tokens.css"),
                "rename it: its property and the tokens share their names".to_string(),
            );
            continue;
        }
        // a var nothing reads changes nothing
        if !component.reads.iter().any(|read| read.name == *property) {
            error(
                var.line,
                "unstyled",
                format!("@var {name}: no var({property}) in the rule of {}", component.label),
                format!("read it in a declaration: calc(var({property}) * 1%), or remove the line"),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::parse_component;
    use crate::tokens::parse_tokens;

    // the codes of the errors of a progress-bar with this doc line and this CSS after its rule
    fn codes(tag: &str, rule: &str, after: &str) -> Vec<&'static str> {
        let mut diags = Vec::new();
        let tokens = parse_tokens(":root {\n  /** @for gap */\n  --space-sm: 8px;\n}\n", &mut diags);
        let src = format!("/**\n * {tag}\n */\ndiv[data-component=\"progress-bar\"] {{\n  {rule}\n}}\n{after}\n");
        let component = parse_component("components/progress-bar.css", &src, &mut diags);
        assert_eq!(diags.len(), 0);
        check_vars(&component, &tokens, &mut diags);
        diags.iter().map(|diag| diag.code).collect()
    }

    const READ: &str = "inline-size: calc(var(--progress) * 1%);";
    const NUMBER: &str = "@property --progress { syntax: \"<number>\"; inherits: true; initial-value: 0; }";

    #[test]
    fn accepts_a_var_that_is_read() {
        // with or without a @property: registering the property is the author's choice
        assert_eq!(codes("@var progress number", READ, "").len(), 0);
        assert_eq!(codes("@var progress? number", READ, NUMBER).len(), 0);
        // a @property without a @var is the component's own
        assert_eq!(codes("@attr data-strong boolean", "&[data-strong] { gap: 0; }", NUMBER).len(), 0);
    }

    #[test]
    fn refuses_a_var_that_is_not_read_or_named_as_a_token() {
        assert_eq!(codes("@var progress number", "gap: 0;", NUMBER), ["unstyled"]);
        assert_eq!(codes("@var space-sm number", "gap: var(--space-sm);", ""), ["duplicate"]);
    }
}
