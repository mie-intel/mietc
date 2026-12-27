mod common;
use common::*;
use std::fs;

const SUM: &str = r#"fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let sum: i64 = input.split_whitespace().map(|n| n.parse::<i64>().unwrap()).sum();
    println!("{sum}");
}
"#;

#[test]
fn rust_model_and_alternatives_are_graded() {
    let (_t, dir) = problem("aplusb");
    fs::remove_file(dir.join("solution.cpp")).unwrap();
    fs::write(dir.join("solution.rs"), SUM).unwrap();
    fs::remove_dir_all(dir.join("solutions")).unwrap();
    fs::create_dir_all(dir.join("solutions/wa")).unwrap();
    fs::write(dir.join("solutions/wa/off.by.one.rs"), SUM.replace("{sum}", "{sum}1")).unwrap();

    let result = mietc(&dir).arg("grade-alt").output().unwrap();
    let out = stdout(&result);
    assert!(result.status.success(), "{out}{}", stderr(&result));
    assert!(out.lines().any(|line| line.starts_with("solution.rs ") && line.contains("AC")), "{out}");
    assert!(out.lines().any(|line| line.starts_with("wa/off.by.one.rs ") && line.contains("WA") && line.contains(" ok")), "{out}");
}

#[test]
fn rust_cache_tracks_flags_and_reports_compile_errors() {
    let (_t, dir) = problem("aplusb");
    let src = dir.join("solutions/ac/sum.rs");
    fs::write(&src, SUM).unwrap();
    let compile = || mietc(&dir).args(["compile", "solutions"]).output().unwrap();
    assert!(stdout(&compile()).contains("compiled solutions/ac/sum.rs"));
    assert!(stdout(&compile()).contains("up to date solutions/ac/sum.rs"));
    fs::write(dir.join("mietc.yaml"), "rust:\n  solution:\n    flags: [--edition=2021]\n").unwrap();
    assert!(stdout(&compile()).contains("compiled solutions/ac/sum.rs"));
    fs::write(src, "fn main( {}").unwrap();
    let result = compile();
    assert!(!result.status.success());
    assert!(stderr(&result).contains("compile error: solutions/ac/sum.rs"), "{}", stderr(&result));
}
