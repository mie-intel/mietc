mod common;
use common::*;
use std::fs;

#[test]
fn verify_ok_fixture() {
    let (_t, dir) = problem("aplusb");
    let o = mietc(&dir).arg("verify").output().unwrap();
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
    assert!(stdout(&o).contains("ok samples/sample_1.in"), "{}", stdout(&o));
    assert!(stdout(&o).contains("ok tc/aplusb_1_2.in"), "{}", stdout(&o));
}

#[test]
fn verify_catches_bad_input() {
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("samples/sample_1.in"), "2  8\n").unwrap();
    let o = mietc(&dir).arg("verify").output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("FAIL samples/sample_1.in"), "{}", stdout(&o));
    assert!(stdout(&o).contains("AssertionError"), "{}", stdout(&o));
}

#[test]
fn verify_sample_count_mismatch() {
    let (_t, dir) = problem("aplusb");
    let cfg = fs::read_to_string(dir.join("config.json")).unwrap().replace("\"sample_cases\": 1", "\"sample_cases\": 2");
    fs::write(dir.join("config.json"), cfg).unwrap();
    let o = mietc(&dir).arg("verify").output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!((stdout(&o) + &stderr(&o)).contains("config.json says sample_cases=2 but samples/ has 1"), "{}{}", stdout(&o), stderr(&o));
}

#[test]
fn config_prints_include_path_and_sources() {
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("mietc.yaml"), "grade:\n  jobs: 3\n").unwrap();
    let o = mietc(&dir).arg("config").output().unwrap();
    let out = stdout(&o);
    assert!(o.status.success(), "{out}");
    assert!(out.contains("tcframe headers: ") && out.contains("include"), "{out}");
    assert!(out.contains("mietc.yaml"), "{out}");
    assert!(out.contains("jobs: 3"), "{out}");
    assert!(out.contains("g++"), "{out}");
}
