// The program itself, run as a user runs it: its commands, what it prints, how it ends.

use std::process::{Command, Output};

// runs kachi with these arguments, from the root of the project
fn kachi(args: &[&str]) -> Output {
    // cargo builds the binary before the tests and gives its path
    Command::new(env!("CARGO_BIN_EXE_kachi"))
        .args(args)
        .output()
        .expect("kachi runs")
}

// what a run printed, as text: (stdout, stderr)
fn printed(output: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

#[test]
fn checks_the_example() {
    let output = kachi(&["check", "example/design"]);
    let (stdout, stderr) = printed(&output);
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout.starts_with("ok: "));
    assert_eq!(stderr, "");
}

#[test]
fn writes_the_example_as_json() {
    let output = kachi(&["json", "example/design"]);
    assert_eq!(output.status.code(), Some(0));
    let model: serde_json::Value = serde_json::from_slice(&output.stdout).expect("JSON");
    assert_eq!(model["version"], 1);
    assert!(!model["tokens"].as_array().expect("tokens").is_empty());
    // a component a reader needs whole: its element, its variant and the attribute it is written as
    let components = model["components"].as_array().expect("components");
    let badge = components.iter().find(|component| component["name"] == "Badge").expect("Badge");
    assert_eq!(badge["element"], "span");
    assert_eq!(badge["variants"][0]["name"], "tone");
    assert_eq!(badge["variants"][0]["attribute"], "data-tone");
}

#[test]
fn writes_the_example_as_one_stylesheet() {
    let output = kachi(&["css", "example/design"]);
    let (stdout, _) = printed(&output);
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout.starts_with("/* Written by kachi from the design system: do not edit. */\n@layer kachi.tokens, kachi.components;\n"));
    // the tokens are in their layer, before the components in theirs
    let tokens = stdout.find("@layer kachi.tokens {").expect("the tokens' layer");
    let components = stdout.find("@layer kachi.components {").expect("the components' layer");
    let token = stdout.find("--space-sm:").expect("a token");
    let badge = stdout.find("span[data-component=\"Badge\"]").expect("a component");
    assert!(tokens < token && token < components && components < badge);
}

#[test]
fn reports_the_errors_of_a_design_system_and_writes_nothing() {
    for command in ["check", "json", "css"] {
        let output = kachi(&[command, "tests/broken"]);
        let (stdout, stderr) = printed(&output);
        // 1: errors in the design system
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(stdout, "");
        // not a terminal: no colors
        assert!(stderr.contains("tokens.css:2\n  error  --color-fg: no @for, so kachi cannot tell where it goes  [token-without-for]\n"));
        assert!(stderr.contains("components/Badge.css:3\n  error  @variant tone: no style for danger  [unstyled]\n"));
        assert!(stderr.ends_with("2 errors\n"));
    }
}

#[test]
fn refuses_a_command_it_does_not_know() {
    for args in [&[][..], &["nope"][..]] {
        let output = kachi(args);
        let (stdout, stderr) = printed(&output);
        // 2: the command could not run
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(stdout, "");
        assert_eq!(stderr, "usage: kachi <check|json|css> [dir]\n");
    }
}

#[test]
fn refuses_a_directory_without_tokens() {
    let output = kachi(&["check", "tests"]);
    let (_, stderr) = printed(&output);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr.starts_with("kachi: tests/tokens.css: "));
}
