//! `mietc init <slug>`: a new problem folder from the built-in template.

use std::fs;
use std::path::Path;

use crate::assets;
use crate::config;

pub fn init(cwd: &Path, slug: &str) -> Result<(), String> {
    // Same rule tcframe's SlugParser applies to the folder name.
    if slug.is_empty() || !slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(format!("slug must match [a-zA-Z0-9-]+, got '{slug}'"));
    }
    let dir = cwd.join(slug);
    if dir.exists() {
        return Err(format!("{slug} already exists"));
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    assets::INIT_TEMPLATES.extract(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    println!("created {slug}/");

    let has_config = cwd.ancestors().any(|d| d.join(config::FILE_NAME).is_file());
    if !has_config {
        fs::write(cwd.join(config::FILE_NAME), assets::MIETC_YAML_TEMPLATE).map_err(|e| e.to_string())?;
        println!("created {}", config::FILE_NAME);
    }
    Ok(())
}

/// `mietc config --init`: write the default mietc.yaml into `dir`.
pub fn write_config(dir: &Path) -> Result<(), String> {
    let path = dir.join(config::FILE_NAME);
    if path.exists() {
        return Err(format!("{} already exists", path.display()));
    }
    fs::write(&path, assets::MIETC_YAML_TEMPLATE).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("created {}", path.display());
    Ok(())
}
