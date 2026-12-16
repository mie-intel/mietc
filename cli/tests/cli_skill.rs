mod common;
use common::*;
use std::fs;
use std::path::{Path, PathBuf};

fn skill_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../skills/mietc")
}

/// Every file of skills/mietc, as (path inside the skill, text), sorted.
fn skill_files() -> Vec<(String, String)> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, String)>) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, base, out);
            } else {
                let rel = p.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
                out.push((rel, fs::read_to_string(&p).unwrap()));
            }
        }
    }
    let mut v = Vec::new();
    walk(&skill_dir(), &skill_dir(), &mut v);
    v.sort();
    v
}

fn read(path: &str) -> String {
    fs::read_to_string(skill_dir().join(path)).unwrap()
}

fn problem_at(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join("config.json"), "{\"memory_limit_mb\": 256, \"time_limit_ms\": 1000}").unwrap();
    fs::write(dir.join("spec.cpp"), "").unwrap();
}

fn has_skill(dir: &Path) -> bool {
    dir.join("mietc/SKILL.md").is_file()
}

/// mietc in `dir` with HOME set to an empty folder inside `t`, so no agent is detected
/// unless the test creates its folder there.
fn mietc_home(t: &tempfile::TempDir, dir: &Path) -> assert_cmd::Command {
    let home = t.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let mut c = mietc(dir);
    c.env("HOME", &home).env("USERPROFILE", &home);
    c
}

// --- the skill stays in step with mietc --------------------------------------

#[test]
fn print_has_every_file_of_the_skill_folder() {
    let o = mietc(Path::new(".")).args(["skill", "print"]).output().unwrap();
    assert!(o.status.success());
    let out = stdout(&o);
    let files = skill_files();
    assert_eq!(out.matches("<!-- mietc skill: ").count(), files.len(), "a file in skills/mietc is missing from FILES in commands/skill.rs");
    for (path, text) in files {
        assert!(out.contains(&format!("<!-- mietc skill: {path} -->")), "{path} not embedded");
        assert!(out.contains(&text), "{path} embedded copy is stale: rebuild");
    }
}

#[test]
fn skill_version_is_mietc_version() {
    let want = format!("mietc-version: \"{}\"", env!("CARGO_PKG_VERSION"));
    assert!(read("SKILL.md").contains(&want), "update {want} in skills/mietc/SKILL.md");
}

#[test]
fn skill_links_every_reference_and_every_link_exists() {
    let skill = read("SKILL.md");
    for (path, _) in skill_files().into_iter().filter(|(p, _)| p.starts_with("references/")) {
        assert!(skill.contains(&format!("]({path})")), "SKILL.md does not link {path}");
    }
    for link in skill.split("](references/").skip(1) {
        let name = link.split(')').next().unwrap();
        assert!(skill_dir().join("references").join(name).is_file(), "SKILL.md links missing references/{name}");
    }
}

#[test]
fn every_command_is_in_the_skill() {
    let o = mietc(Path::new(".")).arg("--help").output().unwrap();
    let help = stdout(&o);
    let commands = read("references/commands.md");
    let section = help.split("Commands:").nth(1).unwrap().split("Options:").next().unwrap();
    for line in section.lines() {
        let Some(cmd) = line.split_whitespace().next() else { continue };
        if cmd == "help" {
            continue;
        }
        assert!(commands.contains(&format!("`mietc {cmd}")), "references/commands.md lacks `mietc {cmd}`");
    }
}

#[test]
fn every_config_key_is_in_the_skill() {
    let t = tempfile::tempdir().unwrap();
    let o = mietc(t.path()).args(["config", "."]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    let doc = read("references/configuration.md");
    // `mietc config` prints the merged config as YAML up to "tools:".
    let mut path: Vec<(usize, String)> = Vec::new();
    for line in stdout(&o).lines().skip_while(|l| !l.starts_with("cpp:")) {
        if line.starts_with("tools:") {
            break;
        }
        let indent = line.len() - line.trim_start().len();
        let Some((key, value)) = line.trim().split_once(':') else { continue };
        path.retain(|(i, _)| *i < indent);
        path.push((indent, key.to_string()));
        if !value.trim().is_empty() {
            let dotted: Vec<&str> = path.iter().map(|(_, k)| k.as_str()).collect();
            let dotted = dotted.join(".");
            assert!(doc.contains(&format!("`{dotted}`")), "references/configuration.md lacks `{dotted}`");
        }
    }
}

// --- mietc skill install -------------------------------------------------------

#[test]
fn install_here_for_named_agents() {
    let t = tempfile::tempdir().unwrap();
    let w = t.path().join("w");
    fs::create_dir(&w).unwrap();
    let o = mietc_home(&t, &w).args(["skill", "install", "--here", "-a", "claude-code", "-a", "codex", "-a", "cursor"]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(has_skill(&w.join(".claude/skills")) && has_skill(&w.join(".agents/skills")));
    assert!(stdout(&o).contains("(Codex, Cursor)"), "one folder shared by both: {}", stdout(&o));
    for (path, text) in skill_files() {
        assert_eq!(fs::read_to_string(w.join(".claude/skills/mietc").join(&path)).unwrap(), text, "{path}");
    }
    let o = mietc_home(&t, &w).args(["skill", "install", "--here", "-a", "codex"]).output().unwrap();
    assert!(stdout(&o).contains("updated"), "{}", stdout(&o));
}

// Windows reads the home folder from the system, not HOME, so it can't be faked.
#[cfg(unix)]
#[test]
fn default_agents_are_the_detected_ones() {
    let t = tempfile::tempdir().unwrap();
    let w = t.path().join("w");
    fs::create_dir(&w).unwrap();
    // Nothing detected: the shared .agents/skills only.
    mietc_home(&t, &w).args(["skill", "install", "--here"]).assert().success();
    assert!(has_skill(&w.join(".agents/skills")) && !w.join(".claude").exists());
    // Claude Code installed: its folder only.
    fs::remove_dir_all(w.join(".agents")).unwrap();
    fs::create_dir_all(t.path().join("home/.claude")).unwrap();
    mietc_home(&t, &w).args(["skill", "install", "--here"]).assert().success();
    assert!(has_skill(&w.join(".claude/skills")) && !w.join(".agents").exists());
}

#[test]
fn unknown_agent_fails() {
    let t = tempfile::tempdir().unwrap();
    let o = mietc_home(&t, t.path()).args(["skill", "install", "--here", "-a", "vim"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("unknown agent 'vim'"), "{}", stderr(&o));
}

#[test]
fn default_goes_to_the_contest_above_a_problem() {
    let t = tempfile::tempdir().unwrap();
    let contest = t.path().join("contest");
    let p = contest.join("a");
    problem_at(&p);
    fs::write(contest.join("mietc.yaml"), "").unwrap();
    // Not a terminal: the suggestion is taken without asking.
    let o = mietc_home(&t, &p).args(["skill", "install", "-a", "claude-code"]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(has_skill(&contest.join(".claude/skills")));
    assert!(!p.join(".claude").exists());
}

#[test]
fn default_for_a_lone_problem_is_here() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("a");
    problem_at(&p);
    let o = mietc_home(&t, &p).args(["skill", "install", "-y", "-a", "codex"]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(has_skill(&p.join(".agents/skills")));
    assert!(!t.path().join(".agents").exists());
}

#[test]
fn contest_flag_without_a_contest_fails() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("a");
    problem_at(&p);
    let o = mietc_home(&t, &p).args(["skill", "install", "--contest"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("no contest folder found"), "{}", stderr(&o));
}

#[test]
fn path_flag() {
    let t = tempfile::tempdir().unwrap();
    let o = mietc_home(&t, t.path()).args(["skill", "install", "--path", "team", "-a", "codex"]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(has_skill(&t.path().join("team/.agents/skills")));
}

#[cfg(unix)]
#[test]
fn global_uses_each_agents_home_folder() {
    let t = tempfile::tempdir().unwrap();
    let o = mietc_home(&t, t.path()).args(["skill", "install", "-g", "-a", "claude-code", "-a", "cursor", "-a", "opencode"]).output().unwrap();
    assert!(o.status.success(), "{}", stderr(&o));
    let home = t.path().join("home");
    for dir in [".claude/skills", ".cursor/skills", ".config/opencode/skills"] {
        assert!(has_skill(&home.join(dir)), "{dir}");
    }
    assert!(!home.join(".agents").exists());
}
