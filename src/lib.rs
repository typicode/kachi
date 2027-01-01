// kachi's core: reads a design system, checks it, and writes what comes out of it.
// The program in main.rs, and later the WebAssembly entry, are built on top of it.

mod base;
mod component;
mod css;
pub mod diag;
mod doc;
mod globals;
pub mod model;
mod reads;
mod rule;
pub mod sources;
mod style;
pub mod stylesheet;
mod suggest;
mod tokens;
mod vars;

// the WebAssembly entry is only built for WebAssembly
#[cfg(target_arch = "wasm32")]
mod wasm;

use serde::Serialize;

use diag::Diag;
use model::Model;
use sources::Sources;

pub const USAGE: &str = "usage: kachi <check|json|css> [dir]";

// what kachi is asked to do
pub enum Command {
    Check,
    Json,
    Css,
}

impl Command {
    // the command of that name, None for one kachi does not know
    pub fn from_name(name: &str) -> Option<Command> {
        match name {
            "check" => Some(Command::Check),
            "json" => Some(Command::Json),
            "css" => Some(Command::Css),
            _ => None,
        }
    }
}

// what a command gives: the caller prints both texts and ends with the code
#[derive(Serialize)]
pub struct Output {
    // 0: done; 1: errors in the design system; 2: the command could not run
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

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

// runs a command on a design system already read; prints nothing: the caller does
// color: for the errors, when a person reads them
pub fn run(command: Command, sources: &Sources, color: bool) -> Output {
    let model = match check(sources) {
        Ok(model) => model,
        Err(diags) => {
            let mut stderr = String::new();
            for diag in &diags {
                // an empty line after each error keeps them apart
                stderr.push_str(&format!("{}\n\n", diag.render(color)));
            }
            stderr.push_str(&format!("{}\n", diag::summary(diags.len(), color)));
            return Output { code: 1, stdout: String::new(), stderr };
        }
    };
    let stdout = match command {
        Command::Check => format!("ok: {} components, {} tokens\n", model.components.len(), model.tokens.len()),
        Command::Json => {
            // a model only holds text, numbers and lists: writing it as JSON cannot fail
            let text = serde_json::to_string_pretty(&model).expect("the model is plain data");
            format!("{text}\n")
        }
        // the stylesheet is the files themselves: only written when they are without error
        Command::Css => stylesheet::write_stylesheet(sources),
    };
    Output { code: 0, stdout, stderr: String::new() }
}

// the same, for a caller that only exchanges text: the command by its name, the files and
// the output as JSON
pub fn run_json(command: &str, sources: &str, color: bool) -> String {
    let could_not_run = |message: String| Output { code: 2, stdout: String::new(), stderr: format!("{message}\n") };
    let output = match (Command::from_name(command), sources::parse_sources(sources)) {
        (Some(command), Ok(sources)) => run(command, &sources, color),
        (None, _) => could_not_run(USAGE.to_string()),
        (_, Err(error)) => could_not_run(format!("kachi: {error}")),
    };
    serde_json::to_string(&output).expect("an output is plain data")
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

    const TOKENS: &str = ":root {\n  /** @for gap */\n  --space-sm: 8px;\n}\n";

    #[test]
    fn runs_a_command() {
        let output = run(Command::Check, &sources(TOKENS), false);
        assert_eq!(output.code, 0);
        assert_eq!(output.stdout, "ok: 0 components, 1 tokens\n");
        assert_eq!(output.stderr, "");
        // a token without @for is an error: nothing on stdout, the errors and their count on stderr
        let output = run(Command::Css, &sources(":root {\n  --space-sm: 8px;\n}\n"), false);
        assert_eq!(output.code, 1);
        assert_eq!(output.stdout, "");
        assert!(output.stderr.contains("[token-without-for]"));
    }

    #[test]
    fn runs_a_command_given_as_text() {
        let files = serde_json::json!({ "tokens": TOKENS, "components": [] }).to_string();
        let output: serde_json::Value = serde_json::from_str(&run_json("check", &files, false)).expect("JSON");
        assert_eq!(output["code"], 0);
        assert_eq!(output["stdout"], "ok: 0 components, 1 tokens\n");
        // a command kachi does not know, and files that are not the JSON it reads
        let output: serde_json::Value = serde_json::from_str(&run_json("lint", &files, false)).expect("JSON");
        assert_eq!(output["code"], 2);
        assert_eq!(output["stderr"], format!("{USAGE}\n"));
        let output: serde_json::Value = serde_json::from_str(&run_json("check", "{}", false)).expect("JSON");
        assert_eq!(output["code"], 2);
        assert!(output["stderr"].as_str().expect("text").starts_with("kachi: sources: missing field"));
    }
}
