use assert_cmd::Command;

#[test]
fn help_lists_all_commands() {
    let out = Command::cargo_bin("mietc").unwrap().arg("--help").output().unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    for c in ["init", "compile", "gen", "verify", "grade", "grade-alt", "sync", "config", "check"] {
        assert!(s.contains(c), "help missing {c}:\n{s}");
    }
}
