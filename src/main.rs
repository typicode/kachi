use std::env;
use std::process;

mod design;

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
    let files = match design::read_design(dir) {
        Ok(files) => files,
        Err(error) => {
            eprintln!("kachi: {error}");
            process::exit(2);
        }
    };
    let components = files
        .keys()
        .filter(|name| name.starts_with("components/"))
        .count();
    println!("ok: {components} components");
}
