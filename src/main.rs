use std::env;
use std::process;
use std::fs;
use std::path::Path;

const USAGE: &str = "usage: kachi check [dir]";

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(|arg| arg.as_str()) {
        Some("check") => {
            let dir = match args.get(2) {
                Some(dir) => dir.as_str(),
                None => ".",
            };
            check(dir);
        }
        _ => {
            eprintln!("{USAGE}");
            process::exit(2);
        }
    }
}

fn check(dir: &str) {
    let components = Path::new(dir).join("components");
    let entries = match fs::read_dir(&components) {
        Ok(entries) => entries,
        Err(error) => {
            eprintln!("kachi: {}: {error}", components.display());
            process::exit(2);
        }
    };
    for entry in entries {
        let path = entry.expect("cannot read directory entry").path();
        if path.extension().is_some_and(|ext| ext == "css") {
            println!("{}", path.display());
        }
    }
}