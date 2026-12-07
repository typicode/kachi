// kachi's core: reads a design system, checks it, and writes what comes out of it.
// The program in main.rs, and later the WebAssembly entry, are built on top of it.

mod base;
mod component;
mod css;
pub mod diag;
mod doc;
pub mod model;
mod rule;
mod slots;
pub mod sources;
mod style;
pub mod stylesheet;
mod suggest;
mod tokens;
mod values;
mod vars;

use diag::Diag;
use model::Model;
use sources::Sources;

// checks a design system already read: touches no disk, so WebAssembly can call it too
// gives what kachi understood of it, or every error found in it
pub fn check(sources: &Sources) -> Result<Model, Vec<Diag>> {
    let mut diags = Vec::new();
    let model = model::build_model(sources, &mut diags);
    if diags.is_empty() {
        Ok(model)
    } else {
        Err(diags)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // a design system made of this tokens.css only
    fn sources(tokens: &str) -> Sources {
        Sources {
            tokens: tokens.to_string(),
            base: None,
            components: Vec::new(),
        }
    }

    #[test]
    fn gives_the_model_of_a_design_system_without_error() {
        let model = check(&sources(":root {\n  /** @for gap */\n  --space-sm: 8px;\n}\n")).ok().unwrap();
        assert_eq!(model.tokens.len(), 1);
    }

    #[test]
    fn gives_the_errors_of_a_design_system() {
        // the same token twice is an error
        let tokens = ":root {\n  /** @for gap */\n  --space-sm: 8px;\n  /** @for gap */\n  --space-sm: 4px;\n}\n";
        let diags = check(&sources(tokens)).err().unwrap();
        assert_eq!(diags.len(), 1);
    }
}
