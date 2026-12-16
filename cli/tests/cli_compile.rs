mod common;
use common::*;
use std::fs;

#[test]
fn compile_all_fixture() {
    let (_t, dir) = problem("aplusb");
    let o = mietc(&dir).arg("compile").output().unwrap();
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
    let exe = if cfg!(windows) { "runner.exe" } else { "runner" };
    assert!(dir.join(".mietc/build").join(exe).is_file());
    assert!(stdout(&o).contains("compiled solution.cpp"), "{}", stdout(&o));
    assert!(stdout(&o).contains("compiled solutions/ac/py_ok.py"), "{}", stdout(&o));
}

#[test]
fn second_compile_is_cached() {
    let (_t, dir) = problem("aplusb");
    mietc(&dir).args(["compile", "solution"]).assert().success();
    let o = mietc(&dir).args(["compile", "solution"]).output().unwrap();
    assert!(stdout(&o).contains("up to date solution.cpp"), "{}", stdout(&o));
}

#[test]
fn flag_change_recompiles() {
    let (_t, dir) = problem("aplusb");
    mietc(&dir).args(["compile", "solution"]).assert().success();
    fs::write(dir.join("mietc.yaml"), "cpp:\n  solution:\n    flags: [-O0]\n").unwrap();
    let o = mietc(&dir).args(["compile", "solution"]).output().unwrap();
    assert!(stdout(&o).contains("compiled solution.cpp"), "{}", stdout(&o));
}

#[test]
fn missing_compiler_message() {
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("mietc.yaml"), "cpp:\n  compiler: nope-g++\n").unwrap();
    let o = mietc(&dir).args(["compile", "solution"]).output().unwrap();
    assert!(!o.status.success());
    assert!(
        stderr(&o).contains("nope-g++ not found — needed to compile solution.cpp; set cpp.compiler in mietc.yaml or add nope-g++ to PATH"),
        "{}",
        stderr(&o)
    );
}

#[test]
fn compile_error_shows_log() {
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("solution.cpp"), "int main() { this is not c++ }\n").unwrap();
    let o = mietc(&dir).args(["compile", "solution"]).output().unwrap();
    assert!(!o.status.success());
    let all = stdout(&o) + &stderr(&o);
    assert!(all.contains("compile error: solution.cpp") && all.contains("error:"), "{all}");
}

#[test]
fn python_syntax_error_is_compile_error_and_writes_nothing() {
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("solutions/ac/py_ok.py"), "def broken(:\n").unwrap();
    let o = mietc(&dir).args(["compile", "solutions"]).output().unwrap();
    assert!(!o.status.success());
    assert!((stdout(&o) + &stderr(&o)).contains("compile error: solutions/ac/py_ok.py"));
    assert!(!dir.join("solutions/ac/__pycache__").exists(), "must not write into tracked folders");
}

#[test]
fn python_compile_errors_beyond_syntax_are_compile_errors() {
    // DOMjudge's py_compile rejects this; a plain parse would not.
    let (_t, dir) = problem("aplusb");
    fs::write(dir.join("solutions/ac/py_ok.py"), "return 1\n").unwrap();
    let o = mietc(&dir).args(["compile", "solutions"]).output().unwrap();
    assert!(!o.status.success());
    assert!((stdout(&o) + &stderr(&o)).contains("compile error: solutions/ac/py_ok.py"));
}

#[test]
fn python_falls_back_to_cpython_with_one_warning() {
    let exe = if cfg!(windows) { "pypy3.exe" } else { "pypy3" };
    let pypy = std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(exe).is_file()));
    if pypy {
        return;
    }
    let (_t, dir) = problem("aplusb");
    let o = mietc(&dir).args(["compile", "solutions"]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    assert_eq!(stderr(&o).matches("pypy3 not found").count(), 1, "{}", stderr(&o));
    let cpython = if cfg!(windows) { "py" } else { "python3" };
    fs::write(dir.join("mietc.yaml"), format!("python:\n  command: {cpython}\n")).unwrap();
    let o = mietc(&dir).args(["compile", "solutions"]).output().unwrap();
    assert!(!stderr(&o).contains("pypy3"), "{}", stderr(&o));
}
