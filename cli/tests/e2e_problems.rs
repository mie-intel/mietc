//! End-to-end on a folder of real problems. Runs only when MIETC_E2E_PROBLEMS
//! points at a directory whose subfolders are problem folders:
//!   MIETC_E2E_PROBLEMS=/path/to/problems cargo test -- --ignored
//! Each problem is copied to a temp dir first; the source folder is never written.
mod common;
use common::*;

#[test]
#[ignore]
fn e2e_every_problem_generates_verifies_and_grades() {
    let Some(root) = std::env::var_os("MIETC_E2E_PROBLEMS") else {
        eprintln!("MIETC_E2E_PROBLEMS not set; skipping");
        return;
    };
    let mut failures = Vec::new();
    for entry in std::fs::read_dir(&root).unwrap().flatten() {
        let src = entry.path();
        if !src.join("config.json").is_file() || !src.join("spec.cpp").is_file() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(&name);
        copy_dir(&src, &dir);
        for args in [vec!["gen"], vec!["verify"], vec!["--jobs", "2", "grade-alt"]] {
            let o = mietc(&dir).args(&args).output().unwrap();
            // grade-alt exits 1 on a verdict mismatch; that is a finding, not a crash.
            let ok = matches!(o.status.code(), Some(0)) || (args.last() == Some(&"grade-alt") && o.status.code() == Some(1));
            if !ok {
                failures.push(format!("{name}: mietc {}: {}", args.join(" "), stderr(&o).trim()));
                break;
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
