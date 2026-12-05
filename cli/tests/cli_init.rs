mod common;
use common::*;
use std::fs;

#[test]
fn init_creates_layout_and_yaml() {
    let tmp = tempfile::tempdir().unwrap();
    let o = mietc(tmp.path()).args(["init", "my-problem"]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    let d = tmp.path().join("my-problem");
    for f in ["config.json", "spec.cpp", "solution.cpp", "scorer.cpp", "verifier.py", "description.tex",
              "samples/sample_1.in", "samples/sample_2.out", "solutions/ac/.gitkeep", "solutions/rte/.gitkeep"] {
        assert!(d.join(f).is_file(), "missing {f}");
    }
    let yaml = fs::read_to_string(tmp.path().join("mietc.yaml")).unwrap();
    assert!(yaml.contains("time_multiplier") && yaml.contains('#'));
}

#[test]
fn init_keeps_existing_yaml_above() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("mietc.yaml"), "grade:\n  jobs: 1\n").unwrap();
    fs::create_dir(tmp.path().join("sub")).unwrap();
    mietc(&tmp.path().join("sub")).args(["init", "p"]).assert().success();
    assert!(!tmp.path().join("sub/mietc.yaml").exists());
    assert_eq!(fs::read_to_string(tmp.path().join("mietc.yaml")).unwrap(), "grade:\n  jobs: 1\n");
}

#[test]
fn init_refuses_existing() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("p")).unwrap();
    let o = mietc(tmp.path()).args(["init", "p"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("p already exists"), "{}", stderr(&o));
}

#[test]
fn init_rejects_bad_slug() {
    let tmp = tempfile::tempdir().unwrap();
    let o = mietc(tmp.path()).args(["init", "bad_slug"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("[a-zA-Z0-9-]+"), "{}", stderr(&o));
}

#[test]
fn init_then_compile_succeeds() {
    let tmp = tempfile::tempdir().unwrap();
    mietc(tmp.path()).args(["init", "fresh"]).assert().success();
    let o = mietc(&tmp.path().join("fresh")).arg("compile").output().unwrap();
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
}

/// The empty template spec makes the tcframe
/// runner segfault; mietc must say so instead of pointing at missing output.
#[cfg(unix)]
#[test]
fn gen_reports_runner_crash() {
    let tmp = tempfile::tempdir().unwrap();
    mietc(tmp.path()).args(["init", "fresh"]).assert().success();
    let o = mietc(&tmp.path().join("fresh")).arg("gen").output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("tcframe runner crashed (signal 11)"), "{}", stderr(&o));
}

#[test]
fn config_init_writes_default_yaml() {
    let tmp = tempfile::tempdir().unwrap();
    let o = mietc(tmp.path()).args(["config", "--init"]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    let yaml = fs::read_to_string(tmp.path().join("mietc.yaml")).unwrap();
    assert!(yaml.contains("time_multiplier") && yaml.contains('#'));
    // The written file must load cleanly as a mietc config.
    fs::create_dir(tmp.path().join("p")).unwrap();
    let o = mietc(&tmp.path().join("p")).args(["config", "."]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
}

#[test]
fn config_init_refuses_to_overwrite() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("mietc.yaml"), "grade:\n  jobs: 1\n").unwrap();
    let o = mietc(tmp.path()).args(["config", "--init"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("mietc.yaml already exists"), "{}", stderr(&o));
    assert_eq!(fs::read_to_string(tmp.path().join("mietc.yaml")).unwrap(), "grade:\n  jobs: 1\n");
}

#[test]
fn readme_yaml_example_matches_config_init() {
    let readme = fs::read_to_string(fixture("../../README.md")).unwrap();
    let block = readme.split("```yaml\n").nth(1).unwrap().split("```").next().unwrap();
    let template = fs::read_to_string(fixture("../../assets/mietc.yaml")).unwrap();
    assert_eq!(block, template, "cli/README.md example drifted from assets/mietc.yaml");
}
