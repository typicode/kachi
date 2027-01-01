// What a file declares beside its component's rule is global to the page: a browser keeps the last
// @keyframes pulse it reads, for every component. So each name is declared once.

use crate::component::Component;
use crate::diag::Diag;
use crate::tokens::Token;

// earlier: the components already read; the errors are added to diags
pub fn check_globals(component: &Component, earlier: &[Component], tokens: &[Token], diags: &mut Vec<Diag>) {
    for (index, global) in component.globals.iter().enumerate() {
        let (rule, name) = (&global.rule, &global.name);
        let mut error = |problem: &str, fix: &str| {
            diags.push(Diag::new(&component.file, global.line, "duplicate", &format!("{rule} {name}: {problem}"), fix));
        };
        // a @property gives a token another initial value, for every component
        if rule == "@property" && tokens.iter().any(|token| token.name == *name) {
            error(
                &format!("{name} is a token of tokens.css"),
                "rename it: a @property is global to the page, and would change the token for every component",
            );
            continue;
        }
        // the files before this one, then this one above the line
        let before = earlier
            .iter()
            .flat_map(|other| other.globals.iter().map(|global| (&other.file, global)))
            .chain(component.globals[..index].iter().map(|global| (&component.file, global)));
        if let Some((file, first)) = before.into_iter().find(|(_, other)| other.rule == *rule && other.name == *name) {
            // pulse -> wheel-pulse, --progress -> --wheel-progress
            let own = match name.strip_prefix("--") {
                Some(name) => format!("--{}-{name}", component.name),
                None => format!("{}-{name}", component.name),
            };
            error(
                &format!("already declared in {file}, line {}", first.line),
                &format!("rename one of them, {own} for instance: {rule} is global to the page, and a browser only keeps the last"),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::parse_component;
    use crate::tokens::parse_tokens;

    // the errors about what these files, (name, what is beside the rule), declare for the page
    fn check(files: &[(&str, &str)]) -> Vec<Diag> {
        let mut diags = Vec::new();
        let tokens = parse_tokens(":root {\n  /** @for gap */\n  --space-sm: 8px;\n}\n", &mut diags);
        let mut components = Vec::new();
        for (name, beside) in files {
            let src = format!("{beside}\ndiv[data-component=\"{name}\"] {{\n}}\n");
            let component = parse_component(&format!("components/{name}.css"), &src, &mut diags);
            assert_eq!(diags.len(), 0);
            components.push(component);
        }
        for (index, component) in components.iter().enumerate() {
            check_globals(component, &components[..index], &tokens, &mut diags);
        }
        diags
    }

    #[test]
    fn accepts_names_declared_once() {
        let files = [
            ("dot", "@keyframes pulse { to { opacity: 0; } }\n@property --size { syntax: \"<number>\"; }"),
            // a @keyframes and a @property have nothing in common; a @font-face has no name
            ("wheel", "@keyframes size { to { opacity: 0; } }\n@font-face { font-family: \"Inter\"; }\n@font-face { font-family: \"Inter\"; }"),
        ];
        assert_eq!(check(&files).len(), 0);
    }

    #[test]
    fn reports_a_name_declared_in_two_files() {
        let keyframes = "@keyframes pulse { to { opacity: 0; } }";
        let diags = check(&[("dot", keyframes), ("wheel", keyframes)]);
        assert_eq!(diags.len(), 1);
        // on the second one, with where the first is
        assert_eq!((diags[0].file.as_str(), diags[0].line, diags[0].code), ("components/wheel.css", 1, "duplicate"));
        assert_eq!(diags[0].message, "@keyframes pulse: already declared in components/dot.css, line 1");
        assert!(diags[0].fix.starts_with("rename one of them, wheel-pulse for instance"));
        let property = "@property --size { syntax: \"<number>\"; }";
        let diags = check(&[("dot", property), ("wheel", property)]);
        assert!(diags[0].fix.starts_with("rename one of them, --wheel-size for instance"));
    }

    #[test]
    fn reports_a_name_declared_twice_in_a_file() {
        // a name can be written between quotes: it is the same
        let diags = check(&[("dot", "@keyframes pulse { to { opacity: 0; } }\n@keyframes \"pulse\" { to { rotate: 1turn; } }")]);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].line, 2);
    }

    #[test]
    fn reports_a_property_named_as_a_token() {
        let diags = check(&[("dot", "@property --space-sm { syntax: \"<length>\"; }")]);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "duplicate");
        assert_eq!(diags[0].message, "@property --space-sm: --space-sm is a token of tokens.css");
    }
}
