//! Judging a program's output: the problem's scorer, or a whitespace-token diff.

use std::fs;
use std::path::Path;

use crate::lang::compile::Program;
use crate::judge::runner::{self, Exit, RunRequest};
use crate::judge::verdict::Verdict;

/// Run `scorer <input> <expected> <got>` (tcframe scorer protocol: prints AC or WA),
/// or compare whitespace-separated tokens when there is no scorer.
pub fn score(scorer: Option<&Program>, input: &Path, expected: &Path, got: &Path, work: &Path) -> Result<Verdict, String> {
    let Some(scorer) = scorer else {
        return Ok(if tokens(expected)? == tokens(got)? { Verdict::Ac } else { Verdict::Wa });
    };
    let mut argv = scorer.argv.clone();
    for p in [input, expected, got] {
        argv.push(p.to_string_lossy().to_string());
    }
    let out = work.join(format!("scorer-{}.out", std::process::id()));
    let req = RunRequest {
        argv,
        stdin: input.to_path_buf(),
        stdout: out.clone(),
        cwd: work.to_path_buf(),
        time_limit_ms: 10_000,
        memory_limit_mb: 2048,
        limit_address_space: true,
        stop: None,
    };
    let r = runner::run(&req).map_err(|e| format!("running scorer: {e}"))?;
    let text = fs::read_to_string(&out).unwrap_or_default();
    let _ = fs::remove_file(&out);
    let case = input.file_name().unwrap_or_default().to_string_lossy();
    if r.exit != Exit::Code(0) || r.killed_by_wall {
        return Err(format!("scorer failed on {case}: exit {:?}", r.exit));
    }
    match text.lines().next().map(str::trim) {
        Some("AC") => Ok(Verdict::Ac),
        Some("WA") => Ok(Verdict::Wa),
        other => Err(format!("scorer failed on {case}: expected AC or WA, got {other:?}")),
    }
}

fn tokens(p: &Path) -> Result<Vec<String>, String> {
    let text = fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(String::from_utf8_lossy(&text).split_whitespace().map(String::from).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use crate::lang::Language;
    use std::fs;

    fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
        let p = dir.join(name);
        fs::write(&p, text).unwrap();
        p
    }

    fn build_scorer(dir: &Path, body: &str) -> Program {
        let src = write(dir, "scorer.cpp", body);
        let out = dir.join(format!("scorer{}", <crate::platform::Current as crate::platform::Platform>::EXE_SUFFIX));
        assert!(std::process::Command::new(<crate::platform::Current as crate::platform::Platform>::default_cpp_compiler()).arg(&src).arg("-o").arg(&out).status().unwrap().success());
        Program { lang: Language::Cpp, argv: vec![out.to_string_lossy().to_string()] }
    }

    const FIXTURE_SCORER: &str = include_str!("../../tests/fixtures/aplusb/scorer.cpp");

    #[test]
    fn scorer_ac_wa() {
        let t = tempfile::tempdir().unwrap();
        let s = build_scorer(t.path(), FIXTURE_SCORER);
        let (i, e) = (write(t.path(), "in", "1 2\n"), write(t.path(), "exp", "3\n"));
        let good = write(t.path(), "good", "3\n");
        let bad = write(t.path(), "bad", "4\n");
        assert_eq!(score(Some(&s), &i, &e, &good, t.path()).unwrap(), Verdict::Ac);
        assert_eq!(score(Some(&s), &i, &e, &bad, t.path()).unwrap(), Verdict::Wa);
    }

    #[test]
    fn scorer_garbage_is_error() {
        let t = tempfile::tempdir().unwrap();
        let s = build_scorer(t.path(), "#include <cstdio>\nint main() { puts(\"maybe\"); }\n");
        let f = write(t.path(), "f", "1\n");
        let err = score(Some(&s), &f, &f, &f, t.path()).unwrap_err();
        assert!(err.contains("scorer"), "{err}");
    }

    #[test]
    fn diff_ignores_whitespace() {
        let t = tempfile::tempdir().unwrap();
        let (e, g) = (write(t.path(), "e", "1  2\n"), write(t.path(), "g", "1 2"));
        assert_eq!(score(None, &e, &e, &g, t.path()).unwrap(), Verdict::Ac);
    }

    #[test]
    fn diff_detects_wrong() {
        let t = tempfile::tempdir().unwrap();
        let (e, g) = (write(t.path(), "e", "1 2\n"), write(t.path(), "g", "1 3\n"));
        assert_eq!(score(None, &e, &e, &g, t.path()).unwrap(), Verdict::Wa);
    }

    #[test]
    fn crlf_vs_lf_equal() {
        let t = tempfile::tempdir().unwrap();
        let (e, g) = (write(t.path(), "e", "10\n20\n"), write(t.path(), "g", "10\r\n20\r\n"));
        assert_eq!(score(None, &e, &e, &g, t.path()).unwrap(), Verdict::Ac);
    }
}
