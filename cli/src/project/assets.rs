//! Files compiled into the binary: tcframe sources and `mietc init` templates.

use std::fs;
use std::path::PathBuf;

use include_dir::{include_dir, Dir};
use sha2::{Digest, Sha256};

static TCFRAME_INCLUDE: Dir = include_dir!("$CARGO_MANIFEST_DIR/../cpp/include");
pub static INIT_TEMPLATES: Dir = include_dir!("$CARGO_MANIFEST_DIR/assets/init");
pub static DEFAULT_SCORER_CPP: &str = include_str!("../../assets/default_scorer.cpp");
pub static MIETC_YAML_TEMPLATE: &str = include_str!("../../assets/mietc.yaml");
static TCFRAME_RUNNER_CPP: &str = include_str!("../../../cpp/src/tcframe/runner.cpp");

fn embedded_hash() -> String {
    fn walk(d: &Dir, h: &mut Sha256) {
        for f in d.files() {
            h.update(f.path().to_string_lossy().as_bytes());
            h.update(f.contents());
        }
        for sub in d.dirs() {
            walk(sub, h);
        }
    }
    let mut h = Sha256::new();
    walk(&TCFRAME_INCLUDE, &mut h);
    h.update(TCFRAME_RUNNER_CPP.as_bytes());
    format!("{:x}", h.finalize())[..12].to_string()
}

/// Directory holding `include/` and `src/tcframe/runner.cpp`, extracted on first use
/// into the user cache dir (one directory per mietc version + content hash).
pub fn tcframe_home() -> Result<PathBuf, String> {
    let base = dirs::cache_dir().ok_or("cannot find a cache directory for tcframe headers")?;
    let home = base.join("mietc").join(format!("{}-{}", env!("CARGO_PKG_VERSION"), embedded_hash()));
    let marker = home.join(".complete");
    if marker.is_file() {
        return Ok(home);
    }
    let err = |e: std::io::Error| format!("extracting tcframe to {}: {e}", home.display());
    fs::create_dir_all(home.join("include")).map_err(err)?;
    TCFRAME_INCLUDE.extract(home.join("include")).map_err(err)?;
    fs::create_dir_all(home.join("src/tcframe")).map_err(err)?;
    fs::write(home.join("src/tcframe/runner.cpp"), TCFRAME_RUNNER_CPP).map_err(err)?;
    fs::write(&marker, "").map_err(err)?;
    Ok(home)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tcframe_home_has_runner_hpp() {
        let home = tcframe_home().unwrap();
        assert!(home.join("include/tcframe/runner.hpp").is_file());
        assert!(home.join("src/tcframe/runner.cpp").is_file());
    }
}
