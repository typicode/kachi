// The WebAssembly entry: what JavaScript calls. It reads no file: JavaScript does.

use wasm_bindgen::prelude::*;

// kachi.run("check", JSON.stringify({ tokens, base, components }), true)
// gives { code, stdout, stderr } as JSON: wasm-bindgen writes the JavaScript that passes the texts
#[wasm_bindgen]
pub fn run(command: &str, sources: &str, color: bool) -> String {
    crate::run_json(command, sources, color)
}

// whether kachi has that command: JavaScript asks before it reads any file,
// since a command kachi does not know gets the usage whatever the directory holds
#[wasm_bindgen]
pub fn knows(command: &str) -> bool {
    crate::Command::from_name(command).is_some()
}
