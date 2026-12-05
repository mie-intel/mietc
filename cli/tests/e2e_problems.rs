//! End-to-end on real problems. Runs only with MIETC_REF_ICPC=<path to ref-icpc>:
//!   MIETC_REF_ICPC=$PWD/../ref-icpc cargo test -- --ignored
//! Problems are copied to a temp dir; the ref-icpc checkout is never written.
mod common;
use common::*;

fn ref_problem(name: &str) -> Option<(tempfile::TempDir, std::path::PathBuf)> {
    let root = std::env::var_os("MIETC_REF_ICPC")?;
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join(name);
    copy_dir(&std::path::Path::new(&root).join(name), &dir);
    Some((tmp, dir))
}

fn run_problem(name: &str) {
    let Some((_t, dir)) = ref_problem(name) else {
        eprintln!("MIETC_REF_ICPC not set; skipping");
        return;
    };
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(o.status.success(), "gen {name}: {}", stderr(&o));
    let o = mietc(&dir).arg("verify").output().unwrap();
    assert!(o.status.success(), "verify {name}: {}{}", stdout(&o), stderr(&o));
    let o = mietc(&dir).args(["--jobs", "2", "grade-alt"]).output().unwrap();
    let out = stdout(&o);
    assert!(matches!(o.status.code(), Some(0 | 1)), "grade-alt {name}: {}", stderr(&o));
    let problem_files = std::fs::read_dir(dir.join("solutions")).unwrap().count();
    assert!(problem_files > 0);
    assert!(out.lines().any(|l| l.starts_with("solution.") && l.contains(" ok")), "{out}");
}

#[test]
#[ignore]
fn e2e_icpc_heist() {
    run_problem("icpc-heist");
}

#[test]
#[ignore]
fn e2e_inc_seat_with_c() {
    run_problem("inc-seat");
}

#[test]
#[ignore]
fn e2e_icpc_dance_with_python() {
    run_problem("icpc-dance");
}
