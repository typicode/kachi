use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

fn read_file(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn read_design(dir: &str) -> Result<BTreeMap<String, String>, String> {
    let components = Path::new(dir).join("components");
    let entries = fs::read_dir(&components)
        .map_err(|error| format!("{}: {error}", components.display()))?;
    let mut files = BTreeMap::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", components.display()))?;
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "css") {
            let content = read_file(&path)?;
            let name = format!("components/{}", entry.file_name().display());
            files.insert(name, content);
        }
    }
    let content = read_file(&Path::new(dir).join("tokens.css"))?;
    files.insert("tokens.css".to_string(), content);
    Ok(files)
}
