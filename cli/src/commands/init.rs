//! `mietc init <slug>`: a new problem folder from the built-in template.

use std::fs;
use std::path::Path;

use crate::project::assets;
use crate::project::config;
use crate::project::template::{self, Source};

/// The new problem folder `cwd/<slug>`, refused if the slug is invalid or the folder exists.
fn new_problem_dir(cwd: &Path, slug: &str) -> Result<std::path::PathBuf, String> {
    // Same rule tcframe's SlugParser applies to the folder name.
    if slug.is_empty() || !slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(format!("slug must match [a-zA-Z0-9-]+, got '{slug}'"));
    }
    let dir = cwd.join(slug);
    if dir.exists() {
        return Err(format!("{slug} already exists"));
    }
    Ok(dir)
}

pub fn init(cwd: &Path, slug: &str) -> Result<(), String> {
    let dir = new_problem_dir(cwd, slug)?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    assets::INIT_TEMPLATES.extract(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    println!("created {slug}/");
    ensure_yaml(cwd)
}

/// `mietc init <slug> -t <name>`: download template `name` into `cwd/<slug>`.
/// Files go to a temp folder first, renamed into place only when all arrived.
pub fn init_template(cwd: &Path, slug: &str, name: &str, src: &Source) -> Result<(), String> {
    let dir = new_problem_dir(cwd, slug)?;
    let index = src.index().map_err(|e| {
        format!("cannot fetch the template index: {e}\n       (mietc init {slug} without -t works offline)")
    })?;
    let t = template::find(&index, name)?;
    template::check_version(t, env!("CARGO_PKG_VERSION"))?;

    let tmp = cwd.join(format!(".{slug}.mietc-tmp"));
    let _ = fs::remove_dir_all(&tmp);
    let fetched = fetch_into(&tmp, t, src).and_then(|()| {
        fs::rename(&tmp, &dir).map_err(|e| format!("{}: {e}", dir.display()))
    });
    if let Err(e) = fetched {
        let _ = fs::remove_dir_all(&tmp);
        return Err(e);
    }
    println!("created {slug}/ from template '{name}'");
    ensure_yaml(cwd)
}

fn fetch_into(tmp: &Path, t: &template::TemplateInfo, src: &Source) -> Result<(), String> {
    fs::create_dir_all(tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    for rel in &t.files {
        let to = tmp.join(template::safe_rel_path(rel)?);
        let bytes = src.read(&format!("{}/{rel}", t.name))?;
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::write(&to, bytes).map_err(|e| format!("{}: {e}", to.display()))?;
    }
    Ok(())
}

/// `mietc init --list`: the templates in the index, one per line.
pub fn list(src: &Source) -> Result<(), String> {
    let mut index = src.index().map_err(|e| format!("cannot fetch the template index: {e}"))?;
    index.sort_by(|a, b| a.name.cmp(&b.name));
    let width = index.iter().map(|t| t.name.len()).max().unwrap_or(0);
    for t in &index {
        println!("{:<width$}  {}", t.name, t.description);
    }
    Ok(())
}

/// Write the default mietc.yaml into `cwd` unless one exists there or above.
fn ensure_yaml(cwd: &Path) -> Result<(), String> {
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
