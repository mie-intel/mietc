//! The templates `mietc init -t` downloads, checked from the repo's template/ folder:
//! index.json must list exactly the files present, and every template must
//! generate, verify and grade with every solution getting its expected verdict.
mod common;
use common::*;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn template_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../template")
}

fn index() -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(template_root().join("index.json")).unwrap()).unwrap()
}

/// Same skip rules as template/build_index.py.
fn files_under(dir: &Path, prefix: &str, out: &mut BTreeSet<String>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let rel = format!("{prefix}{name}");
        if e.path().is_dir() {
            if !["tc", ".mietc", "__pycache__"].contains(&name.as_str()) {
                files_under(&e.path(), &format!("{rel}/"), out);
            }
        } else if !name.ends_with(".pyc") {
            out.insert(rel);
        }
    }
}

#[test]
fn index_is_current() {
    let idx = index();
    let entries = idx["templates"].as_array().unwrap();
    let mut named = BTreeSet::new();
    for t in entries {
        let name = t["name"].as_str().unwrap();
        named.insert(name.to_string());
        let listed: BTreeSet<String> =
            t["files"].as_array().unwrap().iter().map(|f| f.as_str().unwrap().to_string()).collect();
        let mut present = BTreeSet::new();
        files_under(&template_root().join(name), "", &mut present);
        assert_eq!(listed, present, "template/index.json is stale for '{name}': run python3 template/build_index.py");
        assert!(t["min_mietc"].as_str().is_some() && t["description"].as_str().is_some(), "{name}");
    }
    for e in fs::read_dir(template_root()).unwrap().flatten() {
        if e.path().is_dir() {
            let name = e.file_name().to_string_lossy().to_string();
            assert!(named.contains(&name), "template/{name}/ has no entry in template/index.json");
        }
    }
}

#[test]
fn every_template_passes() {
    for t in index()["templates"].as_array().unwrap() {
        let name = t["name"].as_str().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let o = mietc(tmp.path())
            .env("MIETC_TEMPLATE_URL", template_root())
            .args(["init", name, "-t", name])
            .output()
            .unwrap();
        assert!(o.status.success(), "init -t {name}: {}", stderr(&o));
        let dir = tmp.path().join(name);
        for args in [vec!["gen"], vec!["verify"], vec!["--jobs", "2", "grade-alt"]] {
            let o = mietc(&dir).args(&args).output().unwrap();
            let out = stdout(&o);
            assert!(o.status.success(), "{name}: mietc {}:\n{out}{}", args.join(" "), stderr(&o));
            if args.last() == Some(&"grade-alt") {
                assert!(!out.contains("MISMATCH"), "{name}:\n{out}");
                // Every row has a known expected verdict (no "?" in the expected column).
                for line in out.lines().filter(|l| l.contains(".cpp") || l.contains(".py") || l.contains(".c ")) {
                    assert_ne!(line.split_whitespace().nth(1), Some("?"), "{name}: {line}");
                }
            }
        }
    }
}
