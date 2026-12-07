use std::env;
use std::io::{self, IsTerminal};
use std::process;

// the commands live in the library (lib.rs): the program reads the files, prints, and ends
use kachi::{Command, USAGE, sources};

fn main() {
    let args: Vec<String> = env::args().collect();
    // args[0] is the program itself: the command is the first argument after it
    let Some(command) = args.get(1).and_then(|arg| Command::from_name(arg)) else {
        // no command, or one kachi does not know
        eprintln!("{USAGE}");
        process::exit(2);
    };
    let dir = match args.get(2) {
        Some(dir) => dir.as_str(),
        // without a directory, the design system is the current one
        None => ".",
    };
    let sources = match sources::read_sources(dir) {
        Ok(sources) => sources,
        // a file that cannot be read: its path and the system's message
        Err(error) => {
            eprintln!("kachi: {error}");
            // 2: the command could not run
            process::exit(2);
        }
    };
    // colors only when a person reads the errors: not in a file, a pipe, or with NO_COLOR set
    let color = io::stderr().is_terminal() && env::var_os("NO_COLOR").is_none();
    let output = kachi::run(command, &sources, color);
    print!("{}", output.stdout);
    eprint!("{}", output.stderr);
    process::exit(output.code);
}
