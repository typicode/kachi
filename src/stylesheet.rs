// The stylesheet a page loads: every file of the design system in one, each in its layer.

use crate::sources::Sources;

// sources: the files as they are on disk, already checked
pub fn write_stylesheet(sources: &Sources) -> String {
    let mut out = String::from("/* Written by kachi from the design system: do not edit. */\n");
    // The layers, in order: a later one wins over an earlier one, whatever the selectors weigh.
    // Their names start with kachi so that they are not the layers of the page that loads them.
    out.push_str("@layer kachi.tokens, kachi.base, kachi.components;\n\n@layer kachi.tokens {\n");
    out.push_str(&sources.tokens);
    out.push_str("}\n\n");
    if let Some(base) = &sources.base {
        out.push_str("@layer kachi.base {\n");
        out.push_str(base);
        out.push_str("}\n\n");
    }
    out.push_str("@layer kachi.components {\n");
    for component in &sources.components {
        // a checked file leaves nothing open: it can be put in a block as it is
        out.push_str(&component.source);
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::ComponentFile;

    #[test]
    fn writes_every_file_in_its_layer() {
        let sources = Sources {
            tokens: ":root {\n  --space-sm: 8px;\n}\n".to_string(),
            base: Some("body {\n  margin: 0;\n}\n".to_string()),
            components: vec![
                ComponentFile {
                    file: "components/badge.css".to_string(),
                    source: "span[data-component=\"badge\"] {\n  gap: 0;\n}\n".to_string(),
                },
                ComponentFile {
                    file: "components/card.css".to_string(),
                    source: "section[data-component=\"card\"] {\n  gap: 0;\n}\n".to_string(),
                },
            ],
        };
        let out = write_stylesheet(&sources);
        assert_eq!(
            out,
            "/* Written by kachi from the design system: do not edit. */\n@layer kachi.tokens, kachi.base, kachi.components;\n\n@layer kachi.tokens {\n:root {\n  --space-sm: 8px;\n}\n}\n\n@layer kachi.base {\nbody {\n  margin: 0;\n}\n}\n\n@layer kachi.components {\nspan[data-component=\"badge\"] {\n  gap: 0;\n}\nsection[data-component=\"card\"] {\n  gap: 0;\n}\n}\n"
        );
    }
}
