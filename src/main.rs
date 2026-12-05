use std::env;
use std::process;

mod component;
mod css;
mod diag;
mod doc;
mod model;
mod rule;
mod slots;
mod sources;
mod style;
mod suggest;
mod tokens;
mod vars;

const USAGE: &str = "usage: kachi <check|json> [dir]";

fn main() {
    let args: Vec<String> = env::args().collect();
    let dir = match args.get(2) {
        Some(dir) => dir.as_str(),
        // without a directory, the design system is the current one
        None => ".",
    };
    // args[0] is the program itself: the command is the first argument after it
    match args.get(1).map(|arg| arg.as_str()) {
        Some("check") => check(dir),
        Some("json") => json(dir),
        // no command, or one kachi does not know
        _ => {
            eprintln!("{USAGE}");
            process::exit(2);
        }
    }
}

// reads and checks the design system; with an error, prints it and stops the program
fn load(dir: &str) -> model::Model {
    let sources = match sources::read_sources(dir) {
        Ok(sources) => sources,
        // a file that cannot be read: its path and the system's message, exit code 2
        Err(error) => {
            eprintln!("kachi: {error}");
            process::exit(2);
        }
    };
    let mut diags = Vec::new();
    let model = model::build_model(&sources, &mut diags);
    for diag in &diags {
        eprintln!("{diag}");
    }
    // errors in the design system: exit code 1 (2 is for a command that could not run)
    if !diags.is_empty() {
        eprintln!("{} error(s)", diags.len());
        process::exit(1);
    }
    model
}

fn check(dir: &str) {
    let model = load(dir);
    println!(
        "ok: {} components, {} tokens",
        model.components.len(),
        model.tokens.len()
    );
}

fn json(dir: &str) {
    let model = load(dir);
    // a model only holds text, numbers and lists: writing it as JSON cannot fail
    let text = serde_json::to_string_pretty(&model).expect("the model is plain data");
    println!("{text}");
}
