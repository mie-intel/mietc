//! `mietc sync`: add solutions/ files with a folder or name verdict to config.json.

use std::fs;

use serde_json::{json, Value};

use crate::project::problem::Problem;
use crate::judge::verdict::{self, Expected, ExpectedSource};

pub fn sync(problem: &Problem) -> Result<u8, String> {
    let path = problem.dir.join("config.json");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut config: Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let obj = config.as_object_mut().ok_or("config.json is not a JSON object")?;
    let solutions = obj.entry("solutions").or_insert_with(|| json!([]));
    let entries = solutions.as_array_mut().ok_or("config.json: solutions is not a list")?;

    let files = problem.alt_solutions();
    for e in entries.iter() {
        let name = e["filename"].as_str().unwrap_or_default();
        if !files.iter().any(|f| f.rel == name) {
            println!("missing: {name}");
        }
    }

    let mut added = 0;
    for f in &files {
        let (from_path, source) = verdict::resolve_from_path(&f.rel);
        let existing = entries.iter().find(|e| e["filename"] == f.rel.as_str());
        match existing {
            Some(e) => {
                let says = e["verdict"].as_str().unwrap_or_default();
                if source != ExpectedSource::None && Expected::parse(says) != Some(from_path) {
                    let place = if source == ExpectedSource::Folder { "folder" } else { "file name" };
                    println!("conflict: {} config says {says}, {place} says {}", f.rel, from_path.config_str());
                }
            }
            None if source != ExpectedSource::None => {
                entries.push(json!({ "filename": f.rel, "verdict": from_path.config_str() }));
                println!("added {} ({})", f.rel, from_path.config_str());
                added += 1;
            }
            None => {}
        }
    }

    if added == 0 {
        println!("config.json already in sync");
        return Ok(0);
    }
    let out = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())? + "\n";
    fs::write(&path, out).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(0)
}
