use std::fs;
use std::path::Path;

// a component's file, as it is on disk
pub struct ComponentFile {
    // its name in the design system: components/Badge.css
    pub file: String,
    pub source: String,
}

// the design system's files, read from disk
pub struct Sources {
    // the content of tokens.css
    pub tokens: String,
    // the content of base.css, when there is one
    pub base: Option<String>,
    // sorted by file name
    pub components: Vec<ComponentFile>,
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
    components.sort_by(|a, b| a.file.cmp(&b.file));
    Ok(Sources { tokens, base, components })
}
