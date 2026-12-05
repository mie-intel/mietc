mod common;
use common::*;
use std::fs;

/// The table row for `name` (first line starting with it).
fn row<'a>(out: &'a str, name: &str) -> &'a str {
    out.lines().find(|l| l.starts_with(&format!("{name} "))).unwrap_or_else(|| panic!("no row {name} in\n{out}"))
}

#[test]
fn grade_alt_table_and_exit_zero() {
    let (_t, dir) = problem("aplusb");
    let o = mietc(&dir).arg("grade-alt").output().unwrap();
    let out = stdout(&o);
    assert!(o.status.success(), "{out}{}", stderr(&o));
    let header = out.lines().find(|l| l.starts_with("solution")).unwrap();
    for col in ["expected", "got", "max time", "max mem", "status"] {
        assert!(header.contains(col), "{header}");
    }
    assert!(row(&out, "solution.cpp").contains("AC"));
    let wa = row(&out, "wa/off_by_one.cpp");
    assert!(wa.contains("WA on aplusb_1_2") && wa.contains(" ok"), "{wa}");
    let mle = row(&out, "rte/mle.cpp");
    assert!(mle.contains("RTE") && mle.contains("MLE") && mle.contains(" ok"), "{mle}");
    for name in ["ac/py_ok.py", "ac/c_ok.c", "ac/fast.cpp"] {
        assert!(row(&out, name).contains(" ok"), "{}", row(&out, name));
    }
    for name in ["tle-quadratic.cpp", "alt_tle.cpp", "tle/loop.cpp"] {
        let r = row(&out, name);
        assert!(r.contains("TLE") && r.contains(" ok"), "{r}");
    }
    assert!(row(&out, "rte/abort.cpp").contains(" ok"));
    assert!(out.contains("time limit 1.0s · slowest AC "), "{out}");
    assert!(out.contains("s (") && out.contains("x headroom)"), "{out}");
    assert!(row(&out, "ac/fast.cpp").contains("s ") && row(&out, "ac/fast.cpp").contains("MB"));
}

#[test]
fn grade_alt_mismatch_exit_one() {
    let (_t, dir) = problem("aplusb");
    fs::rename(dir.join("solutions/wa/off_by_one.cpp"), dir.join("solutions/ac/off_by_one.cpp")).unwrap();
    let o = mietc(&dir).arg("grade-alt").output().unwrap();
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    assert!(row(&stdout(&o), "ac/off_by_one.cpp").contains("MISMATCH"));
}

#[test]
fn full_shows_every_case() {
    let (_t, dir) = problem("aplusb");
    fs::remove_dir_all(dir.join("solutions/tle")).unwrap();
    fs::remove_file(dir.join("solutions/alt_tle.cpp")).unwrap();
    fs::remove_file(dir.join("solutions/tle-quadratic.cpp")).unwrap();
    let o = mietc(&dir).args(["grade-alt", "--full"]).output().unwrap();
    let out = stdout(&o);
    let block = out.split("wa/off_by_one.cpp\n").nth(1).unwrap_or_else(|| panic!("no breakdown block in\n{out}"));
    for case in ["aplusb_sample_1", "aplusb_1_1", "aplusb_1_2", "aplusb_1_3"] {
        let line = block.lines().find(|l| l.trim_start().starts_with(case)).unwrap_or_else(|| panic!("{case} missing\n{block}"));
        assert!(line.contains('s') && line.contains("MB"), "{line}");
    }
}

#[test]
fn unknown_expected_warns_not_mismatch() {
    let (_t, dir) = problem("aplusb");
    fs::copy(dir.join("solution.cpp"), dir.join("solutions/mystery.cpp")).unwrap();
    let o = mietc(&dir).arg("grade-alt").output().unwrap();
    let out = stdout(&o);
    assert!(o.status.success(), "{out}");
    assert!(out.contains("no expected verdict for mystery.cpp (add it to config.json or put it in solutions/<verdict>/)"), "{out}");
    assert!(row(&out, "mystery.cpp").contains(" ?"), "{}", row(&out, "mystery.cpp"));
}

#[test]
fn do_not_run_is_skipped() {
    let (_t, dir) = problem("aplusb");
    let cfg = fs::read_to_string(dir.join("config.json")).unwrap().replace("TIME_LIMIT_EXCEEDED", "DO_NOT_RUN");
    fs::write(dir.join("config.json"), cfg).unwrap();
    let o = mietc(&dir).arg("grade-alt").output().unwrap();
    assert!(row(&stdout(&o), "alt_tle.cpp").contains("skipped"), "{}", stdout(&o));
}

#[test]
fn color_always_has_green_ac() {
    let (_t, dir) = problem("aplusb");
    fs::remove_dir_all(dir.join("solutions")).unwrap();
    let mut c = assert_cmd::Command::cargo_bin("mietc").unwrap();
    let o = c.current_dir(&dir).args(["--color", "always", "grade-alt"]).output().unwrap();
    assert!(stdout(&o).contains("\x1b[32mAC"), "{}", stdout(&o));
}

#[test]
fn grade_single_default_model() {
    let (_t, dir) = problem("aplusb");
    let o = mietc(&dir).arg("grade").output().unwrap();
    let out = stdout(&o);
    assert!(o.status.success(), "{out}{}", stderr(&o));
    for case in ["aplusb_sample_1", "aplusb_1_1", "aplusb_1_2", "aplusb_1_3"] {
        assert!(out.lines().any(|l| l.contains(case) && l.contains("AC")), "{case}\n{out}");
    }
    assert!(out.contains("solution.cpp: AC"), "{out}");
}

#[test]
fn grade_single_named_solution() {
    let (_t, dir) = problem("aplusb");
    let o = mietc(&dir).args(["grade", "solutions/wa/off_by_one.cpp"]).output().unwrap();
    assert!(stdout(&o).contains("solutions/wa/off_by_one.cpp: WA"), "{}", stdout(&o));
}

#[test]
fn grade_alt_shows_portability_ce() {
    let (_t, dir) = problem("aplusb");
    fs::remove_dir_all(dir.join("solutions")).unwrap();
    fs::create_dir_all(dir.join("solutions/ac")).unwrap();
    fs::write(dir.join("solutions/ac/bad_case.cpp"), "#include <Cstdio>\nint main() {}\n").unwrap();
    let o = mietc(&dir).arg("grade-alt").output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    let r = row(&stdout(&o), "ac/bad_case.cpp").to_string();
    assert!(r.contains("CE (portability)") && r.contains("MISMATCH"), "{r}");
}

#[test]
fn grade_alt_interactive() {
    let (_t, dir) = problem("interactive");
    let o = mietc(&dir).arg("grade-alt").output().unwrap();
    let out = stdout(&o);
    assert!(o.status.success(), "{out}{}", stderr(&o));
    assert!(row(&out, "wa/always_one.cpp").contains(" ok"));
    assert!(row(&out, "tle/spin_on_small.cpp").contains(" ok"));
}

#[test]
fn deep_recursion_is_ac() {
    let (_t, dir) = problem("aplusb");
    fs::remove_dir_all(dir.join("solutions")).unwrap();
    fs::create_dir_all(dir.join("solutions/ac")).unwrap();
    fs::copy(fixture("programs/deep.cpp"), dir.join("solutions/ac/deep.cpp")).unwrap();
    let o = mietc(&dir).arg("grade-alt").output().unwrap();
    assert!(row(&stdout(&o), "ac/deep.cpp").contains(" ok"), "{}", stdout(&o));
}

#[test]
fn old_outputs_are_cleared_before_grading() {
    let (_t, dir) = problem("aplusb");
    fs::remove_dir_all(dir.join("solutions")).unwrap();
    let stale = dir.join(".mietc/out/solution_cpp/stale.out");
    fs::create_dir_all(stale.parent().unwrap()).unwrap();
    fs::write(&stale, "x").unwrap();
    mietc(&dir).arg("grade-alt").assert().success();
    assert!(!stale.exists());
}

#[test]
fn grade_alt_without_scorer() {
    let (_t, dir) = problem("aplusb");
    fs::remove_file(dir.join("scorer.cpp")).unwrap();
    fs::remove_dir_all(dir.join("solutions/tle")).unwrap();
    fs::remove_file(dir.join("solutions/alt_tle.cpp")).unwrap();
    fs::remove_file(dir.join("solutions/tle-quadratic.cpp")).unwrap();
    let o = mietc(&dir).arg("grade-alt").output().unwrap();
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
    assert!(row(&stdout(&o), "wa/off_by_one.cpp").contains(" ok"));
}
