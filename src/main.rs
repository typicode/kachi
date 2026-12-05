use std::env;
use std::io::{self, IsTerminal};
use std::process;

mod base;
mod component;
mod css;
mod diag;
mod doc;
mod model;
mod rule;
mod slots;
mod sources;
mod style;
mod stylesheet;
mod suggest;
mod tokens;
mod values;
mod vars;

const USAGE: &str = "usage: kachi <check|json|css> [dir]";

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
        Some("css") => css(dir),
        // no command, or one kachi does not know
        _ => {
            eprintln!("{USAGE}");
            process::exit(2);
        }
    }
}

// reads and checks the design system; with an error, prints it and stops the program
// gives the files as read, and what kachi understood of them
fn load(dir: &str) -> (sources::Sources, model::Model) {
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
    // errors in the design system: exit code 1 (2 is for a command that could not run)
    if !diags.is_empty() {
        // colors only when a person reads the errors: not in a file, a pipe, or with NO_COLOR set
        let color = io::stderr().is_terminal() && env::var_os("NO_COLOR").is_none();
        for diag in &diags {
            // an empty line after each error keeps them apart
            eprintln!("{}\n", diag.render(color));
        }
        eprintln!("{}", diag::summary(diags.len(), color));
        process::exit(1);
    }
    (sources, model)
}

fn check(dir: &str) {
    let (_, model) = load(dir);
    println!(
        "ok: {} components, {} tokens",
        model.components.len(),
        model.tokens.len()
    );
}

fn json(dir: &str) {
    let (_, model) = load(dir);
    // a model only holds text, numbers and lists: writing it as JSON cannot fail
    let text = serde_json::to_string_pretty(&model).expect("the model is plain data");
    println!("{text}");
}

fn css(dir: &str) {
    // the stylesheet is the files themselves: only written when they are without error
    let (sources, _) = load(dir);
    print!("{}", stylesheet::write_stylesheet(&sources));
}
