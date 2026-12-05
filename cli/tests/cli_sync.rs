mod common;
use common::*;
use std::fs;

fn config(dir: &std::path::Path) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(dir.join("config.json")).unwrap()).unwrap()
}

#[test]
fn sync_adds_folder_entries() {
    let (_t, dir) = problem("aplusb");
    let o = mietc(&dir).arg("sync").output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(stdout(&o).contains("added wa/off_by_one.cpp (WRONG_ANSWER)"), "{}", stdout(&o));
    assert!(stdout(&o).contains("added tle-quadratic.cpp (TIME_LIMIT_EXCEEDED)"), "{}", stdout(&o));
    let c = config(&dir);
    let sols = c["solutions"].as_array().unwrap();
    assert_eq!(sols[0]["filename"], "alt_tle.cpp");
    assert!(sols.iter().any(|s| s["filename"] == "ac/py_ok.py" && s["verdict"] == "ACCEPTED"));
    assert!(sols.iter().any(|s| s["filename"] == "rte/mle.cpp" && s["verdict"] == "RUNTIME_ERROR"));
    assert_eq!(sols.len(), 9);
    assert!(fs::read_to_string(dir.join("config.json")).unwrap().ends_with("}\n"));
}

#[test]
fn sync_preserves_unknown_keys_and_order() {
    let (_t, dir) = problem("aplusb");
    let text = fs::read_to_string(dir.join("config.json")).unwrap().replacen("\"solutions\"", "\"zzz\": 1,\n  \"solutions\"", 1);
    fs::write(dir.join("config.json"), text).unwrap();
    mietc(&dir).arg("sync").assert().success();
    let keys: Vec<String> = config(&dir).as_object().unwrap().keys().cloned().collect();
    assert_eq!(keys, ["code", "title", "memory_limit_mb", "time_limit_ms", "sample_cases", "zzz", "solutions", "executable_name"]);
}

#[test]
fn sync_reports_conflict_without_changing() {
    let (_t, dir) = problem("aplusb");
    let text = fs::read_to_string(dir.join("config.json")).unwrap().replace("alt_tle.cpp", "wa/off_by_one.cpp");
    fs::write(dir.join("config.json"), text).unwrap();
    let o = mietc(&dir).arg("sync").output().unwrap();
    assert!(stdout(&o).contains("conflict: wa/off_by_one.cpp config says TIME_LIMIT_EXCEEDED, folder says WRONG_ANSWER"), "{}", stdout(&o));
    let c = config(&dir);
    let e = c["solutions"].as_array().unwrap().iter().find(|s| s["filename"] == "wa/off_by_one.cpp").unwrap().clone();
    assert_eq!(e["verdict"], "TIME_LIMIT_EXCEEDED");
}

#[test]
fn sync_reports_missing() {
    let (_t, dir) = problem("aplusb");
    fs::remove_file(dir.join("solutions/alt_tle.cpp")).unwrap();
    let o = mietc(&dir).arg("sync").output().unwrap();
    assert!(stdout(&o).contains("missing: alt_tle.cpp"), "{}", stdout(&o));
}

#[test]
fn sync_noop_leaves_file_bytes_identical() {
    let (_t, dir) = problem("aplusb");
    mietc(&dir).arg("sync").assert().success();
    let before = fs::read(dir.join("config.json")).unwrap();
    let o = mietc(&dir).arg("sync").output().unwrap();
    assert!(stdout(&o).contains("config.json already in sync"), "{}", stdout(&o));
    assert_eq!(fs::read(dir.join("config.json")).unwrap(), before);
}
