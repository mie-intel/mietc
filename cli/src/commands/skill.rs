//! `mietc skill`: the agent skill that teaches AI agents to use mietc, built into
//! the binary so the installed skill always matches this version of mietc.

use std::fs;
use std::io::{BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use crate::project::config;

/// The files of skills/mietc, by path inside the skill. include_str! (unlike
/// include_dir!) makes cargo rebuild when one changes; tests/cli_skill.rs checks
/// that this list covers the whole folder.
const FILES: &[(&str, &str)] = &[
    ("SKILL.md", include_str!("../../../skills/mietc/SKILL.md")),
    ("references/commands.md", include_str!("../../../skills/mietc/references/commands.md")),
    ("references/configuration.md", include_str!("../../../skills/mietc/references/configuration.md")),
    ("references/generator.md", include_str!("../../../skills/mietc/references/generator.md")),
    ("references/problem-folder.md", include_str!("../../../skills/mietc/references/problem-folder.md")),
    ("references/troubleshooting.md", include_str!("../../../skills/mietc/references/troubleshooting.md")),
];

/// Where agents look for skills, relative to a project folder or the home folder:
/// Claude Code, and the shared `.agents` folder other agents read.
const SKILL_DIRS: &[&str] = &[".claude/skills/mietc", ".agents/skills/mietc"];

/// Where `mietc skill install` should put the skill.
pub enum Location {
    Contest,
    Here,
    Global,
    Path(PathBuf),
    /// Suggest one and ask (or take the suggestion with `yes` or without a terminal).
    Ask { yes: bool },
}

/// `mietc skill print`: every file, for pasting into an agent.
pub fn print() -> Result<u8, String> {
    let mut out = std::io::stdout().lock();
    for (i, (path, text)) in FILES.iter().enumerate() {
        if i > 0 {
            writeln!(out).map_err(|e| e.to_string())?;
        }
        writeln!(out, "<!-- mietc skill: {path} -->\n").map_err(|e| e.to_string())?;
        write!(out, "{text}").map_err(|e| e.to_string())?;
    }
    Ok(0)
}

/// `mietc skill install`.
pub fn install(location: Location) -> Result<u8, String> {
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let contest = find_contest(&cwd);
    let base = match location {
        Location::Contest => contest.ok_or(
            "no contest folder found: no mietc.yaml above and no other problem folders next to this one; use --here, --global or --path",
        )?,
        Location::Here => cwd,
        Location::Global => dirs::home_dir().ok_or("cannot find your home folder; use --path")?,
        Location::Path(p) => std::path::absolute(&p).map_err(|e| e.to_string())?,
        Location::Ask { yes } => {
            let choices = choices(&cwd, contest);
            if yes || !std::io::stdin().is_terminal() {
                choices[0].0.clone()
            } else {
                ask(&choices)?
            }
        }
    };
    for dir in SKILL_DIRS {
        let target = base.join(dir);
        let replaced = target.exists();
        write_skill(&target)?;
        println!("{} {}", if replaced { "updated" } else { "installed" }, target.display());
    }
    println!("mietc skill {} is ready; agents opened in {} or below will find it", env!("CARGO_PKG_VERSION"), base.display());
    Ok(0)
}

fn is_problem(dir: &Path) -> bool {
    dir.join("config.json").is_file() && dir.join("spec.cpp").is_file()
}

/// The contest folder around `cwd`: the nearest mietc.yaml above (from the problem's
/// parent when `cwd` is a problem folder), else a folder holding problem folders
/// other than `cwd`.
fn find_contest(cwd: &Path) -> Option<PathBuf> {
    let start = if is_problem(cwd) { cwd.parent()? } else { cwd };
    if let Some(d) = start.ancestors().find(|d| d.join(config::FILE_NAME).is_file()) {
        return Some(d.to_path_buf());
    }
    let others = fs::read_dir(start).ok()?.flatten().map(|e| e.path()).any(|p| p != cwd && is_problem(&p));
    others.then(|| start.to_path_buf())
}

/// The places to offer, the suggested one first.
fn choices(cwd: &Path, contest: Option<PathBuf>) -> Vec<(PathBuf, &'static str)> {
    let mut v = Vec::new();
    match contest {
        Some(c) if c == cwd => v.push((c, "this folder: the contest, every problem below it")),
        Some(c) => {
            v.push((c, "the contest: every problem below it"));
            v.push((cwd.to_path_buf(), "this folder only"));
        }
        None => v.push((cwd.to_path_buf(), "this folder")),
    }
    if let Some(home) = dirs::home_dir() {
        v.push((home, "global: every folder on this machine (~/.claude/skills, ~/.agents/skills)"));
    }
    v
}

fn ask(choices: &[(PathBuf, &str)]) -> Result<PathBuf, String> {
    println!("Where should the mietc skill go?");
    for (i, (path, what)) in choices.iter().enumerate() {
        let default = if i == 0 { "  (default)" } else { "" };
        println!("  {}) {}  {what}{default}", i + 1, path.display());
    }
    print!("Choice [1]: ");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line).map_err(|e| e.to_string())?;
    let line = line.trim();
    if line.is_empty() {
        return Ok(choices[0].0.clone());
    }
    match line.parse::<usize>() {
        Ok(n) if (1..=choices.len()).contains(&n) => Ok(choices[n - 1].0.clone()),
        _ => Err(format!("'{line}' is not a choice (1-{})", choices.len())),
    }
}

/// Write the skill into `target`, replacing what an older mietc put there.
fn write_skill(target: &Path) -> Result<(), String> {
    let err = |e: std::io::Error| format!("{}: {e}", target.display());
    if target.is_dir() {
        fs::remove_dir_all(target).map_err(err)?;
    } else if target.exists() {
        return Err(format!("{} exists and is not a folder", target.display()));
    }
    for (path, text) in FILES {
        let file = target.join(path);
        fs::create_dir_all(file.parent().unwrap()).map_err(err)?;
        fs::write(&file, text).map_err(err)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problem(dir: &Path) {
        fs::create_dir_all(dir).unwrap();
        fs::write(dir.join("config.json"), "{}").unwrap();
        fs::write(dir.join("spec.cpp"), "").unwrap();
    }

    #[test]
    fn contest_is_the_nearest_mietc_yaml_above() {
        let t = tempfile::tempdir().unwrap();
        fs::write(t.path().join("mietc.yaml"), "").unwrap();
        let p = t.path().join("round1/a");
        problem(&p);
        assert_eq!(find_contest(&p), Some(t.path().to_path_buf()));
        assert_eq!(find_contest(&t.path().join("round1")), Some(t.path().to_path_buf()));
    }

    #[test]
    fn contest_without_yaml_needs_other_problems() {
        let t = tempfile::tempdir().unwrap();
        let a = t.path().join("a");
        problem(&a);
        assert_eq!(find_contest(&a), None, "a lone problem is not a contest");
        problem(&t.path().join("b"));
        assert_eq!(find_contest(&a), Some(t.path().to_path_buf()));
        assert_eq!(find_contest(t.path()), Some(t.path().to_path_buf()));
    }

    #[test]
    fn suggestion_is_the_contest_else_here() {
        let here = Path::new("/x/contest/a");
        let c = choices(here, Some(PathBuf::from("/x/contest")));
        assert_eq!(c[0].0, Path::new("/x/contest"));
        assert_eq!(c[1].0, here);
        assert_eq!(choices(here, None)[0].0, here);
        let at_root = choices(Path::new("/x/contest"), Some(PathBuf::from("/x/contest")));
        assert_eq!(at_root[0].0, Path::new("/x/contest"));
        assert_ne!(at_root.get(1).map(|c| c.0.as_path()), Some(Path::new("/x/contest")));
    }

    #[test]
    fn install_replaces_an_older_copy() {
        let t = tempfile::tempdir().unwrap();
        let target = t.path().join(".claude/skills/mietc");
        fs::create_dir_all(target.join("references")).unwrap();
        fs::write(target.join("references/old.md"), "stale").unwrap();
        write_skill(&target).unwrap();
        assert!(!target.join("references/old.md").exists());
        assert_eq!(fs::read_to_string(target.join("SKILL.md")).unwrap(), FILES[0].1);
    }
}
