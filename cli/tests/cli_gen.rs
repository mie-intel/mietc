mod common;
use common::*;
use std::fs;

#[test]
fn gen_creates_tc() {
    let (_t, dir) = problem("aplusb");
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
    for f in ["aplusb_sample_1.in", "aplusb_sample_1.out", "aplusb_1_1.in", "aplusb_1_3.out"] {
        assert!(dir.join("tc").join(f).is_file(), "missing {f}");
    }
    assert_eq!(fs::read_to_string(dir.join("tc/aplusb_1_2.out")).unwrap(), "2000000000\n");
}

#[test]
fn gen_skips_when_fresh() {
    let (_t, dir) = problem("aplusb");
    mietc(&dir).arg("gen").assert().success();
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(stdout(&o).contains("tc/ up to date"), "{}", stdout(&o));
}

#[test]
fn gen_reruns_after_spec_edit() {
    let (_t, dir) = problem("aplusb");
    mietc(&dir).arg("gen").assert().success();
    let mut spec = fs::read_to_string(dir.join("spec.cpp")).unwrap();
    spec.push_str("// edited\n");
    fs::write(dir.join("spec.cpp"), spec).unwrap();
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(!stdout(&o).contains("up to date"), "{}", stdout(&o));
    assert!(stdout(&o).contains("tc/ generated"), "{}", stdout(&o));
}

/// tcframe's own log is not shown; mietc prints one line per test case and a summary.
#[test]
fn gen_prints_mietc_output_only() {
    let (_t, dir) = problem("aplusb");
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
    let out = stdout(&o);
    assert!(out.contains("tc/ generated"), "{out}");
    assert!(out.lines().any(|l| l.starts_with("aplusb_1_1 ") && l.ends_with("  ok")), "{out}");
    for noise in ["Generating test cases", "SAMPLE TEST CASES", "Generation finished", ": OK"] {
        assert!(!out.contains(noise), "{out}");
    }
}

#[test]
fn gen_reruns_after_solution_edit() {
    let (_t, dir) = problem("aplusb");
    mietc(&dir).arg("gen").assert().success();
    let sol = fs::read_to_string(dir.join("solution.cpp")).unwrap();
    fs::write(dir.join("solution.cpp"), sol + "\n").unwrap();
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(!stdout(&o).contains("up to date"), "{}", stdout(&o));
}

#[test]
fn gen_reruns_when_tc_deleted() {
    let (_t, dir) = problem("aplusb");
    mietc(&dir).arg("gen").assert().success();
    fs::remove_dir_all(dir.join("tc")).unwrap();
    mietc(&dir).arg("gen").assert().success();
    assert!(dir.join("tc/aplusb_1_1.in").is_file());
}

#[test]
fn gen_fails_on_violated_constraint() {
    let (_t, dir) = problem("aplusb");
    let spec = fs::read_to_string(dir.join("spec.cpp")).unwrap().replace("CASE(A = 1, B = 1);", "CASE(A = 0, B = 1);");
    fs::write(dir.join("spec.cpp"), spec).unwrap();
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(!o.status.success());
    let (out, err) = (stdout(&o), stderr(&o));
    assert!(err.contains("generation failed (1 of"), "{err}");
    // The failing case is listed with its reason, in mietc's format.
    assert!(out.lines().any(|l| l.starts_with("aplusb_1_1 ") && l.ends_with("  FAILED")), "{out}");
    assert!(out.contains("Does not satisfy") && !out.contains("Reasons:"), "{out}");
    // A failed generation must not be cached as fresh.
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(!stdout(&o).contains("up to date"));
}

#[test]
fn gen_path_with_space() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("with space").join("aplusb");
    copy_dir(&fixture("aplusb"), &dir);
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
    assert!(dir.join("tc/aplusb_1_1.out").is_file());
}

#[test]
fn gen_detects_bad_sample() {
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("samples/sample_1.out"), "11\n").unwrap();
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("samples/sample_1.out does not match model solution output"), "{}", stderr(&o));
}

#[test]
fn gen_detects_missing_sample() {
    let (_t, dir) = problem("aplusb");
    fs::remove_file(dir.join("samples/sample_1.in")).unwrap();
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("samples/sample_1.in is missing"), "{}", stderr(&o));
}

#[test]
fn gen_interactive_fixture() {
    let (_t, dir) = problem("interactive");
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
    assert!(dir.join("tc/interactive_1.in").is_file());
}

#[test]
fn gen_without_scorer_uses_default_scorer() {
    let (_t, dir) = problem("aplusb");
    fs::remove_file(dir.join("scorer.cpp")).unwrap();
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
    assert!(dir.join("tc/aplusb_1_1.out").is_file());
}

#[test]
fn default_scorer_ignores_whitespace_and_detects_wrong() {
    let (_t, dir) = problem("aplusb");
    fs::remove_file(dir.join("scorer.cpp")).unwrap();
    fs::write(dir.join("samples/sample_1.out"), "  10  \n\n").unwrap();
    mietc(&dir).arg("gen").assert().success();
    fs::write(dir.join("samples/sample_1.out"), "11\n").unwrap();
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(stderr(&o).contains("samples/sample_1.out does not match"), "{}", stderr(&o));
}

/// Model solutions with deep recursion must not crash during generation
/// (tcframe runs them under the default 8MB stack; DOMjudge allows much more).
#[test]
fn gen_deep_recursion_model() {
    let (_t, dir) = problem("aplusb");
    fs::copy(fixture("programs/deep.cpp"), dir.join("solution.cpp")).unwrap();
    let o = mietc(&dir).arg("gen").output().unwrap();
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
}
