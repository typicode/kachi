use std::fs;
use std::path::Path;

use serde::Deserialize;

// a component's file, as it is on disk
#[derive(Deserialize)]
// a key kachi does not know is an error, not a key left out: "Base" is not "base"
#[serde(deny_unknown_fields)]
pub struct ComponentFile {
    // its name in the design system: components/badge.css
    pub file: String,
    pub source: String,
}

// the design system's files, read from disk or given as JSON
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sources {
    // the content of tokens.css
    pub tokens: String,
    // the content of base.css, when there is one
    pub base: Option<String>,
    // sorted by file name
    pub components: Vec<ComponentFile>,
}

// by name, without the extension: page before page-title (with it, the hyphen comes before the dot)
fn sort_components(components: &mut [ComponentFile]) {
    components.sort_by(|a, b| a.file.trim_end_matches(".css").cmp(b.file.trim_end_matches(".css")));
}

fn read_file(path: &Path) -> Result<String, String> {
    // the system's error does not name the file: the path goes in front of it
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn read_sources(dir: &str) -> Result<Sources, String> {
    let dir = Path::new(dir);
    // tokens.css is required: nothing can be checked without the tokens
    let tokens = read_file(&dir.join("tokens.css"))?;
    // base.css is optional: a design system can leave the page to the application
    let base_path = dir.join("base.css");
    let base = if base_path.exists() {
        Some(read_file(&base_path)?)
    } else {
        None
    };
    let folder = dir.join("components");
    let entries =
        fs::read_dir(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let mut components = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", folder.display()))?;
        let path = entry.path();
        // anything else in components/ is not a component
        if path.extension().is_some_and(|ext| ext == "css") {
            let source = read_file(&path)?;
            let file = format!("components/{}", entry.file_name().display());
            components.push(ComponentFile { file, source });
        }
    }
    // read_dir gives the files in no particular order
    sort_components(&mut components);
    Ok(Sources { tokens, base, components })
}

// the files as JSON, for a caller that read them itself: JavaScript, through WebAssembly
// { "tokens": "…", "base": "…", "components": [{ "file": "components/badge.css", "source": "…" }] }
pub fn parse_sources(json: &str) -> Result<Sources, String> {
    let mut sources: Sources = serde_json::from_str(json).map_err(|error| format!("sources: {error}"))?;
    // the caller gives the files in its own order
    sort_components(&mut sources.components);
    Ok(sources)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sources_from_json() {
        let json = r#"{
            "tokens": ":root {}",
            "components": [
                { "file": "components/page-title.css", "source": "d" },
                { "file": "components/page.css", "source": "c" },
                { "file": "components/card.css", "source": "b" },
                { "file": "components/badge.css", "source": "a" }
            ]
        }"#;
        let sources = parse_sources(json).ok().unwrap();
        assert_eq!(sources.tokens, ":root {}");
        // base is an Option: left out of the JSON, it is None
        assert_eq!(sources.base, None);
        // sorted by name, as when read from disk: page before page-title, though - comes before .
        let files: Vec<&str> = sources.components.iter().map(|component| component.file.as_str()).collect();
        assert_eq!(files, ["components/badge.css", "components/card.css", "components/page.css", "components/page-title.css"]);
        assert_eq!(sources.components[1].source, "b");
    }

    #[test]
    fn says_what_is_wrong_in_the_json() {
        // tokens is required
        let error = parse_sources(r#"{ "components": [] }"#).err().unwrap();
        assert!(error.starts_with("sources: missing field `tokens`"));
        // a key that is not one of the three
        let error = parse_sources(r#"{ "tokens": "", "Base": "", "components": [] }"#).err().unwrap();
        assert!(error.starts_with("sources: unknown field `Base`"));
    }
}
