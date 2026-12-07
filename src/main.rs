use std::env;
use std::io::{self, IsTerminal};
use std::process;

// the modules live in the library (lib.rs): the program only uses them
use kachi::{diag, model, sources, stylesheet};

const USAGE: &str = "usage: kachi <check|json|css> [dir]";

// why a command gives no result
enum Failure {
    // a file that cannot be read: its path and the system's message
    Read(String),
    // the errors found in the design system
    Invalid(Vec<diag::Diag>),
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let dir = match args.get(2) {
        Some(dir) => dir.as_str(),
        // without a directory, the design system is the current one
        None => ".",
    };
    // args[0] is the program itself: the command is the first argument after it
    let result = match args.get(1).map(|arg| arg.as_str()) {
        Some("check") => check(dir),
        Some("json") => json(dir),
        Some("css") => css(dir),
        // no command, or one kachi does not know
        _ => {
            eprintln!("{USAGE}");
            process::exit(2);
        }
    };
    // only here does the program print and decide how it ends
    match result {
        Ok(text) => print!("{text}"),
        Err(Failure::Read(error)) => {
            eprintln!("kachi: {error}");
            // 2: the command could not run
            process::exit(2);
        }
        Err(Failure::Invalid(diags)) => {
            // colors only when a person reads the errors: not in a file, a pipe, or with NO_COLOR set
            let color = io::stderr().is_terminal() && env::var_os("NO_COLOR").is_none();
            for diag in &diags {
                // an empty line after each error keeps them apart
                eprintln!("{}\n", diag.render(color));
            }
            eprintln!("{}", diag::summary(diags.len(), color));
            // 1: errors in the design system
            process::exit(1);
        }
    }
}

// reads and checks the design system
// gives the files as read, and what kachi understood of them
fn load(dir: &str) -> Result<(sources::Sources, model::Model), Failure> {
    // ? stops here and gives the failure back to the caller
    let sources = sources::read_sources(dir).map_err(Failure::Read)?;
    let model = kachi::check(&sources).map_err(Failure::Invalid)?;
    Ok((sources, model))
}

fn check(dir: &str) -> Result<String, Failure> {
    let (_, model) = load(dir)?;
    Ok(format!(
        "ok: {} components, {} tokens\n",
        model.components.len(),
        model.tokens.len()
    ))
}

fn json(dir: &str) -> Result<String, Failure> {
    let (_, model) = load(dir)?;
    // a model only holds text, numbers and lists: writing it as JSON cannot fail
    let text = serde_json::to_string_pretty(&model).expect("the model is plain data");
    Ok(format!("{text}\n"))
}

fn css(dir: &str) -> Result<String, Failure> {
    // the stylesheet is the files themselves: only written when they are without error
    let (sources, _) = load(dir)?;
    Ok(stylesheet::write_stylesheet(&sources))
}
