// The WebAssembly entry: what JavaScript calls. It reads no file: JavaScript does.

use wasm_bindgen::prelude::*;

// kachi.run("check", JSON.stringify({ tokens, base, components }), true)
// gives { code, stdout, stderr } as JSON: wasm-bindgen writes the JavaScript that passes the texts
#[wasm_bindgen]
pub fn run(command: &str, sources: &str, color: bool) -> String {
    crate::run_json(command, sources, color)
}
