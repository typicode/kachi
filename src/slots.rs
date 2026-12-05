use crate::component::Component;
use crate::diag::Diag;
use crate::suggest::did_you_mean;

// "did you mean Card? ", or nothing when no component has a close name
fn suggestion(name: &str, components: &[Component]) -> String {
    let names: Vec<&str> = components.iter().map(|c| c.name.as_str()).collect();
    match did_you_mean(name, &names) {
        Some(close) => format!("did you mean {close}? "),
        None => String::new(),
    }
}

// a slot and the @host of the component in it say the same thing from both sides:
// each side is checked against the other
pub fn check_slots(components: &[Component], diags: &mut Vec<Diag>) {
    for component in components {
        let name = &component.name;
        // from the slot to the component in it
        for slot in &component.slots {
            let child = &slot.component;
            let Some(found) = components.iter().find(|c| c.name == *child) else {
                diags.push(Diag {
                    file: component.file.clone(),
                    line: slot.line,
                    code: "unknown-component",
                    message: format!("{name}: no component {child}"),
                    fix: format!(
                        "{}create components/{child}.css, with @host {name}",
                        suggestion(child, components)
                    ),
                });
                continue;
            };
            if !found.hosts.contains(name) {
                // a component that already has hosts gets one more
                let mut hosts = found.hosts.clone();
                hosts.push(name.clone());
                diags.push(Diag {
                    file: component.file.clone(),
                    line: slot.line,
                    code: "slot-without-host",
                    message: format!(
                        "{child} fills a slot of {name}, but does not name {name} as a host"
                    ),
                    fix: format!(
                        "in {}, write @host {}: a component in a slot is only rendered by its hosts",
                        found.file,
                        hosts.join("|")
                    ),
                });
            }
        }
        // from the component to its hosts
        for host in &component.hosts {
            let Some(found) = components.iter().find(|c| c.name == *host) else {
                diags.push(Diag {
                    file: component.file.clone(),
                    line: component.host_line,
                    code: "unknown-component",
                    message: format!("{name}: no component {host}"),
                    fix: format!(
                        "{}name an existing component in @host",
                        suggestion(host, components)
                    ),
                });
                continue;
            };
            if !found.slots.iter().any(|slot| slot.component == *name) {
                diags.push(Diag {
                    file: component.file.clone(),
                    line: component.host_line,
                    code: "host-without-slot",
                    message: format!(
                        "{name} names {host} as a host, but {host} has no slot for it: nothing can show it"
                    ),
                    fix: format!(
                        "in {}, add a slot: @slot items? {name}+ (or @slot item {name} for exactly one; the name is yours to choose)",
                        found.file
                    ),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::parse_component;

    // the errors about slots and hosts of a design system given as (name, doc comment lines)
    fn check(files: &[(&str, &str)]) -> Vec<Diag> {
        let mut diags = Vec::new();
        let mut components = Vec::new();
        for (name, tags) in files {
            let file = format!("components/{name}.css");
            let src = format!("/**\n{tags}\n */\ndiv[data-component=\"{name}\"] {{\n}}\n");
            components.push(parse_component(&file, &src, &mut diags));
        }
        assert_eq!(diags.len(), 0);
        check_slots(&components, &mut diags);
        diags
    }

    #[test]
    fn accepts_a_slot_and_its_host() {
        let diags = check(&[
            ("Card", " * @slot header? CardHeader"),
            ("CardHeader", " * @host Card\n * @content text"),
        ]);
        assert_eq!(diags.len(), 0);
    }

    #[test]
    fn reports_a_slot_for_a_missing_component() {
        let diags = check(&[
            ("Card", " * @slot header CardHeadr"),
            ("CardHeader", " * @host Card"),
        ]);
        assert_eq!(diags[0].code, "unknown-component");
        assert_eq!(diags[0].file, "components/Card.css");
        assert_eq!(diags[0].line, 2);
        assert!(diags[0].fix.starts_with("did you mean CardHeader? "));
    }

    #[test]
    fn reports_a_slot_whose_component_has_no_host() {
        let diags = check(&[("Card", " * @slot action? Button"), ("Button", " * @content text")]);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, "slot-without-host");
        assert_eq!(diags[0].file, "components/Card.css");
        assert!(diags[0].fix.starts_with("in components/Button.css, write @host Card:"));
    }

    #[test]
    fn adds_the_host_to_the_ones_already_there() {
        let diags = check(&[
            ("Card", " * @slot body Body"),
            ("Dialog", " * @slot body Body"),
            ("Body", " * @host Card"),
        ]);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].file, "components/Dialog.css");
        assert!(diags[0].fix.starts_with("in components/Body.css, write @host Card|Dialog:"));
    }

    #[test]
    fn reports_a_host_that_is_missing_or_has_no_slot() {
        let diags = check(&[
            ("Card", " * @content"),
            ("CardHeader", " * @host Card"),
            ("CardFooter", " * @host Crad"),
        ]);
        // in the order of the components: CardHeader, then CardFooter
        let codes: Vec<&str> = diags.iter().map(|diag| diag.code).collect();
        assert_eq!(codes, ["host-without-slot", "unknown-component"]);
        assert_eq!(diags[0].file, "components/CardHeader.css");
        assert_eq!(diags[0].line, 2);
        assert_eq!(diags[1].file, "components/CardFooter.css");
        assert!(diags[1].fix.starts_with("did you mean Card? "));
    }
}
