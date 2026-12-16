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

/// An agent the skill can be installed for, with the ids and folders the `skills`
/// CLI (skills.sh) uses, so both tools put skills in the same places.
#[derive(Debug)]
struct Agent {
    id: &'static str,
    name: &'static str,
    /// Skills folder inside a project.
    project: &'static str,
    /// Skills folder inside the home folder.
    global: &'static str,
    /// A folder in the home folder that shows the agent is installed.
    marker: Option<&'static str>,
}

const AGENTS: &[Agent] = &[
    Agent { id: "claude-code", name: "Claude Code", project: ".claude/skills", global: ".claude/skills", marker: Some(".claude") },
    Agent { id: "codex", name: "Codex", project: ".agents/skills", global: ".agents/skills", marker: Some(".codex") },
    Agent { id: "cursor", name: "Cursor", project: ".agents/skills", global: ".cursor/skills", marker: Some(".cursor") },
    Agent { id: "gemini-cli", name: "Gemini CLI", project: ".agents/skills", global: ".gemini/skills", marker: Some(".gemini") },
    Agent { id: "github-copilot", name: "GitHub Copilot", project: ".agents/skills", global: ".copilot/skills", marker: Some(".copilot") },
    Agent { id: "opencode", name: "OpenCode", project: ".agents/skills", global: ".config/opencode/skills", marker: Some(".config/opencode") },
    // The shared folder most agents read; the choice when none is detected.
    Agent { id: "universal", name: "Other agents", project: ".agents/skills", global: ".agents/skills", marker: None },
];

/// Where `mietc skill install` should put the skill.
pub enum Location {
    Contest,
    Here,
    Global,
    Path(PathBuf),
    /// Suggest one and ask (or take the suggestion without a terminal or with --yes).
    Ask,
}

/// A folder to install into: a project folder, or the home folder (global).
#[derive(Clone, Debug, PartialEq)]
struct Target {
    base: PathBuf,
    global: bool,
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

/// `mietc skill install`. `agent_ids` empty: the detected agents (asked in a terminal).
pub fn install(location: Location, agent_ids: &[String], yes: bool) -> Result<u8, String> {
    let interactive = !yes && std::io::stdin().is_terminal();
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let home = dirs::home_dir();
    let project = |base: PathBuf| Target { base, global: false };
    let target = match location {
        Location::Contest => project(find_contest(&cwd).ok_or(
            "no contest folder found: no mietc.yaml above and no other problem folders next to this one; use --here, --global or --path",
        )?),
        Location::Here => project(cwd),
        Location::Global => Target { base: home.clone().ok_or("cannot find your home folder; use --path")?, global: true },
        Location::Path(p) => project(std::path::absolute(&p).map_err(|e| e.to_string())?),
        Location::Ask => {
            let choices = choices(&cwd, find_contest(&cwd), home.as_deref());
            if interactive { ask_location(&choices)? } else { choices[0].0.clone() }
        }
    };

    let detected = detected(home.as_deref());
    let agents: Vec<&Agent> = if !agent_ids.is_empty() {
        parse_agents(agent_ids)?
    } else if interactive {
        ask_agents(&detected)?
    } else {
        detected
    };

    // Several agents share a folder (.agents/skills): write each folder once.
    let mut dirs: Vec<(PathBuf, Vec<&str>)> = Vec::new();
    for a in &agents {
        let dir = target.base.join(if target.global { a.global } else { a.project }).join("mietc");
        match dirs.iter_mut().find(|(d, _)| *d == dir) {
            Some((_, names)) => names.push(a.name),
            None => dirs.push((dir, vec![a.name])),
        }
    }
    for (dir, names) in &dirs {
        let replaced = dir.exists();
        write_skill(dir)?;
        println!("{} {} ({})", if replaced { "updated" } else { "installed" }, dir.display(), names.join(", "));
    }
    let scope = if target.global { "anywhere on this machine".to_string() } else { format!("in {} or below", target.base.display()) };
    println!("mietc skill {} is ready for agents opened {scope}", env!("CARGO_PKG_VERSION"));
    Ok(0)
}

/// Agents named on the command line; `*` is every agent.
fn parse_agents(ids: &[String]) -> Result<Vec<&'static Agent>, String> {
    if ids.iter().any(|i| i == "*") {
        return Ok(AGENTS.iter().collect());
    }
    ids.iter()
        .map(|id| {
            AGENTS.iter().find(|a| a.id == id).ok_or_else(|| {
                let known: Vec<&str> = AGENTS.iter().map(|a| a.id).collect();
                format!("unknown agent '{id}' (one of: {}, or '*' for all)", known.join(", "))
            })
        })
        .collect()
}

/// Agents installed for this user (their folder exists in the home folder), or
/// the shared `.agents/skills` folder when none is.
fn detected(home: Option<&Path>) -> Vec<&'static Agent> {
    let found: Vec<&Agent> = AGENTS
        .iter()
        .filter(|a| a.marker.zip(home).is_some_and(|(m, h)| h.join(m).is_dir()))
        .collect();
    if found.is_empty() { AGENTS.iter().filter(|a| a.marker.is_none()).collect() } else { found }
}

fn ask_agents(detected: &[&'static Agent]) -> Result<Vec<&'static Agent>, String> {
    println!("Which agents should get it?");
    for (i, a) in AGENTS.iter().enumerate() {
        let mark = if detected.iter().any(|d| d.id == a.id) { "  (detected)" } else { "" };
        println!("  {}) {:<15} {:<15} {}{mark}", i + 1, a.name, a.id, a.project);
    }
    let default: Vec<String> =
        AGENTS.iter().enumerate().filter(|(_, a)| detected.iter().any(|d| d.id == a.id)).map(|(i, _)| (i + 1).to_string()).collect();
    let line = prompt(&format!("Agents, comma-separated [{}]: ", default.join(",")))?;
    if line.is_empty() {
        return Ok(detected.to_vec());
    }
    line.split(',')
        .map(|n| match n.trim().parse::<usize>() {
            Ok(k) if (1..=AGENTS.len()).contains(&k) => Ok(&AGENTS[k - 1]),
            _ => Err(format!("'{}' is not a choice (1-{})", n.trim(), AGENTS.len())),
        })
        .collect()
}

fn prompt(question: &str) -> Result<String, String> {
    print!("{question}");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line).map_err(|e| e.to_string())?;
    Ok(line.trim().to_string())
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
fn choices(cwd: &Path, contest: Option<PathBuf>, home: Option<&Path>) -> Vec<(Target, &'static str)> {
    let project = |base: &Path| Target { base: base.to_path_buf(), global: false };
    let mut v = Vec::new();
    match contest {
        Some(c) if c == cwd => v.push((project(&c), "this folder: the contest, every problem below it")),
        Some(c) => {
            v.push((project(&c), "the contest: every problem below it"));
            v.push((project(cwd), "this folder only"));
        }
        None => v.push((project(cwd), "this folder")),
    }
    if let Some(home) = home {
        v.push((Target { base: home.to_path_buf(), global: true }, "global: every folder on this machine"));
    }
    v
}

fn ask_location(choices: &[(Target, &str)]) -> Result<Target, String> {
    println!("Where should the mietc skill go?");
    for (i, (t, what)) in choices.iter().enumerate() {
        let default = if i == 0 { "  (default)" } else { "" };
        println!("  {}) {}  {what}{default}", i + 1, t.base.display());
    }
    let line = prompt("Choice [1]: ")?;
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
        let home = Some(Path::new("/home/me"));
        let c = choices(here, Some(PathBuf::from("/x/contest")), home);
        assert_eq!(c[0].0, Target { base: "/x/contest".into(), global: false });
        assert_eq!(c[1].0, Target { base: here.into(), global: false });
        assert_eq!(c[2].0, Target { base: "/home/me".into(), global: true });
        assert_eq!(choices(here, None, home)[0].0.base, here);
        let at_root = choices(Path::new("/x/contest"), Some(PathBuf::from("/x/contest")), None);
        assert_eq!(at_root.len(), 1);
    }

    #[test]
    fn agents_by_id_and_star() {
        let ids = |v: Vec<&Agent>| v.iter().map(|a| a.id).collect::<Vec<_>>();
        assert_eq!(ids(parse_agents(&["codex".into(), "claude-code".into()]).unwrap()), ["codex", "claude-code"]);
        assert_eq!(parse_agents(&["*".into()]).unwrap().len(), AGENTS.len());
        assert!(parse_agents(&["vim".into()]).unwrap_err().contains("unknown agent 'vim'"));
    }

    #[test]
    fn detection_falls_back_to_the_shared_folder() {
        let t = tempfile::tempdir().unwrap();
        let ids = |v: Vec<&Agent>| v.iter().map(|a| a.id).collect::<Vec<_>>();
        assert_eq!(ids(detected(Some(t.path()))), ["universal"]);
        assert_eq!(ids(detected(None)), ["universal"]);
        fs::create_dir_all(t.path().join(".claude")).unwrap();
        fs::create_dir_all(t.path().join(".config/opencode")).unwrap();
        assert_eq!(ids(detected(Some(t.path()))), ["claude-code", "opencode"]);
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
