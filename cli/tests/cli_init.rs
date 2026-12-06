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

fn with_templates(dir: &std::path::Path) -> assert_cmd::Command {
    let mut c = mietc(dir);
    c.env("MIETC_TEMPLATE_URL", fixture("templates"));
    c
}

#[test]
fn init_from_template() {
    let tmp = tempfile::tempdir().unwrap();
    let o = with_templates(tmp.path()).args(["init", "p", "-t", "tiny"]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(stdout(&o).contains("created p/ from template 'tiny'"), "{}", stdout(&o));
    for f in ["spec.cpp", "samples/sample_1.in", "verifier.py"] {
        assert_eq!(
            fs::read(tmp.path().join("p").join(f)).unwrap(),
            fs::read(fixture("templates/tiny").join(f)).unwrap(),
            "{f}"
        );
    }
    assert!(tmp.path().join("mietc.yaml").is_file());
    // --template is the long form.
    with_templates(tmp.path()).args(["init", "q", "--template", "tiny"]).assert().success();
    assert!(tmp.path().join("q/spec.cpp").is_file());
}

#[test]
fn init_list() {
    let tmp = tempfile::tempdir().unwrap();
    let o = with_templates(tmp.path()).args(["init", "--list"]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    let out = stdout(&o);
    assert!(out.lines().any(|l| l.starts_with("tiny") && l.contains("A + B fixture")), "{out}");
    assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 0);
}

#[test]
fn init_template_unknown() {
    let tmp = tempfile::tempdir().unwrap();
    let o = with_templates(tmp.path()).args(["init", "p", "-t", "nope"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("no template 'nope'") && stderr(&o).contains("tiny"), "{}", stderr(&o));
    assert!(!tmp.path().join("p").exists());
}

#[test]
fn init_template_too_new() {
    let tmp = tempfile::tempdir().unwrap();
    let o = with_templates(tmp.path()).args(["init", "p", "-t", "future"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("needs mietc 99.0.0 or newer"), "{}", stderr(&o));
    assert!(!tmp.path().join("p").exists());
}

#[test]
fn init_template_missing_file_leaves_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let o = with_templates(tmp.path()).args(["init", "p", "-t", "broken"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("missing.cpp"), "{}", stderr(&o));
    let left: Vec<_> = fs::read_dir(tmp.path()).unwrap().flatten().map(|e| e.file_name()).collect();
    assert!(left.is_empty(), "left behind: {left:?}");
}

#[test]
fn init_template_existing_slug() {
    let tmp = tempfile::tempdir().unwrap();
    fs::create_dir(tmp.path().join("p")).unwrap();
    let o = mietc(tmp.path())
        .env("MIETC_TEMPLATE_URL", "/nonexistent/templates")
        .args(["init", "p", "-t", "tiny"])
        .output()
        .unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("p already exists"), "{}", stderr(&o));
}

#[test]
fn init_template_offline_hint() {
    let tmp = tempfile::tempdir().unwrap();
    let o = mietc(tmp.path())
        .env("MIETC_TEMPLATE_URL", "/nonexistent/templates")
        .args(["init", "p", "-t", "tiny"])
        .output()
        .unwrap();
    assert!(!o.status.success());
    let err = stderr(&o);
    assert!(err.contains("index.json") && err.contains("without -t works offline"), "{err}");
    assert!(!tmp.path().join("p").exists());
}

#[test]
fn init_without_slug_needs_list() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(!mietc(tmp.path()).arg("init").output().unwrap().status.success());
}
