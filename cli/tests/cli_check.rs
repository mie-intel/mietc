mod common;
use common::*;
use std::fs;

#[test]
fn check_clean_fixture_exits_zero() {
    let (_t, dir) = problem("aplusb");
    let o = mietc(&dir).arg("check").output().unwrap();
    assert!(o.status.success(), "{}", stdout(&o));
    assert!(stdout(&o).contains("0 errors"), "{}", stdout(&o));
}

#[test]
fn check_warnings_only_exits_zero() {
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("solutions/ac/fast.cpp"), "#include <cstdio>\nint main() { long a; }\n").unwrap();
    let o = mietc(&dir).arg("check").output().unwrap();
    assert!(o.status.success());
    assert!(stdout(&o).contains("warning solutions/ac/fast.cpp:2"), "{}", stdout(&o));
    assert!(stdout(&o).contains("0 errors, 1 warning"), "{}", stdout(&o));
}

#[test]
fn check_errors_exit_one() {
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("solutions/ac/fast.cpp"), "#include <Vector>\nint main() {}\n").unwrap();
    let o = mietc(&dir).arg("check").output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(stdout(&o).contains("error solutions/ac/fast.cpp:1 include-case"), "{}", stdout(&o));
}

#[test]
fn warnings_can_be_silenced() {
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("solutions/ac/fast.cpp"), "int main() { long a; }\n").unwrap();
    fs::write(dir.join("mietc.yaml"), "check:\n  warnings: false\n").unwrap();
    let o = mietc(&dir).arg("check").output().unwrap();
    assert!(!stdout(&o).contains("warning "), "{}", stdout(&o));
}

#[test]
fn compile_refuses_portability_error() {
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("solution.cpp"), "#include <Cstdio>\nint main() {}\n").unwrap();
    let o = mietc(&dir).args(["compile", "solution"]).output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    let all = stdout(&o) + &stderr(&o);
    assert!(all.contains("compile error (portability): solution.cpp") && all.contains("include-case"), "{all}");
}
