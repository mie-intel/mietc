//! Verdicts a run can get, and the verdict a solution is expected to get.

pub use crate::project::problem::SolutionEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Ac,
    Wa,
    Tle,
    Rte,
    Mle,
    Ce,
}

impl Verdict {
    pub fn short(self) -> &'static str {
        match self {
            Verdict::Ac => "AC",
            Verdict::Wa => "WA",
            Verdict::Tle => "TLE",
            Verdict::Rte => "RTE",
            Verdict::Mle => "MLE",
            Verdict::Ce => "CE",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected {
    Accepted,
    WrongAnswer,
    TimeLimitExceeded,
    RuntimeError,
    Incorrect,
    DoNotRun,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedSource {
    Config,
    Folder,
    Token,
    None,
}

const NAMES: [(Expected, &str, &str); 6] = [
    (Expected::Accepted, "ACCEPTED", "AC"),
    (Expected::WrongAnswer, "WRONG_ANSWER", "WA"),
    (Expected::TimeLimitExceeded, "TIME_LIMIT_EXCEEDED", "TLE"),
    (Expected::RuntimeError, "RUNTIME_ERROR", "RTE"),
    (Expected::Incorrect, "INCORRECT_SOLUTION", "INC"),
    (Expected::DoNotRun, "DO_NOT_RUN", "SKIP"),
];

impl Expected {
    pub fn parse(config_value: &str) -> Option<Expected> {
        NAMES.iter().find(|n| n.1 == config_value).map(|n| n.0)
    }

    pub fn config_str(self) -> &'static str {
        NAMES.iter().find(|n| n.0 == self).map_or("", |n| n.1)
    }

    pub fn short(self) -> &'static str {
        NAMES.iter().find(|n| n.0 == self).map_or("?", |n| n.2)
    }

    /// Whether a run that got `got` matches this expectation.
    pub fn satisfied_by(self, got: Verdict) -> bool {
        use Verdict::*;
        match self {
            Expected::Accepted => got == Ac,
            Expected::WrongAnswer => got == Wa,
            Expected::TimeLimitExceeded => got == Tle,
            Expected::RuntimeError => matches!(got, Rte | Mle),
            Expected::Incorrect => matches!(got, Wa | Rte | Mle),
            Expected::DoNotRun | Expected::Unknown => false,
        }
    }
}

/// Verdict words recognised in folder names and file names.
fn from_word(word: &str) -> Option<Expected> {
    match word.to_ascii_lowercase().as_str() {
        "ac" => Some(Expected::Accepted),
        "wa" => Some(Expected::WrongAnswer),
        "tle" => Some(Expected::TimeLimitExceeded),
        "rte" => Some(Expected::RuntimeError),
        "inc" | "incorrect" => Some(Expected::Incorrect),
        _ => None,
    }
}

/// Expected verdict of `rel_path` (relative to solutions/): config.json entry,
/// then parent folder, then the first verdict word in the file name.
pub fn resolve(rel_path: &str, entries: &[SolutionEntry]) -> (Expected, ExpectedSource) {
    if let Some(e) = entries.iter().find(|e| e.filename == rel_path) {
        return (Expected::parse(&e.verdict).unwrap_or(Expected::Unknown), ExpectedSource::Config);
    }
    resolve_from_path(rel_path)
}

/// Same as [`resolve`] but ignoring config.json.
pub fn resolve_from_path(rel_path: &str) -> (Expected, ExpectedSource) {
    let (folder, file) = match rel_path.rsplit_once('/') {
        Some((dir, file)) => (dir.split('/').next(), file),
        None => (None, rel_path),
    };
    if let Some(e) = folder.and_then(from_word) {
        return (e, ExpectedSource::Folder);
    }
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    if let Some(e) = stem.split(['_', '-']).find_map(from_word) {
        return (e, ExpectedSource::Token);
    }
    (Expected::Unknown, ExpectedSource::None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(f: &str, v: &str) -> SolutionEntry {
        SolutionEntry { filename: f.into(), verdict: v.into() }
    }

    #[test]
    fn config_wins() {
        assert_eq!(resolve("wa/x.cpp", &[entry("wa/x.cpp", "ACCEPTED")]), (Expected::Accepted, ExpectedSource::Config));
    }

    #[test]
    fn folder() {
        assert_eq!(resolve("tle/x.cpp", &[]), (Expected::TimeLimitExceeded, ExpectedSource::Folder));
        assert_eq!(resolve("incorrect/x.cpp", &[]), (Expected::Incorrect, ExpectedSource::Folder));
    }

    #[test]
    fn token_existing_names() {
        assert_eq!(resolve("tle-quadratic.cpp", &[]), (Expected::TimeLimitExceeded, ExpectedSource::Token));
        assert_eq!(resolve("alt-solution_vector_wa-gpt.cpp", &[]).0, Expected::WrongAnswer);
        assert_eq!(resolve("alt-solution_zanite_ac_bitmask.py", &[]).0, Expected::Accepted);
        assert_eq!(resolve("WA_foo.cpp", &[]).0, Expected::WrongAnswer);
        assert_eq!(resolve("inc_ub.cpp", &[]).0, Expected::Incorrect);
    }

    #[test]
    fn no_false_token() {
        assert_eq!(resolve("swap.cpp", &[]), (Expected::Unknown, ExpectedSource::None));
    }

    #[test]
    fn parses_config_strings() {
        assert_eq!(Expected::parse("INCORRECT_SOLUTION"), Some(Expected::Incorrect));
        assert_eq!(Expected::parse("DO_NOT_RUN"), Some(Expected::DoNotRun));
        assert_eq!(Expected::parse("nope"), None);
        assert_eq!(Expected::RuntimeError.config_str(), "RUNTIME_ERROR");
    }

    #[test]
    fn satisfaction() {
        assert!(Expected::Accepted.satisfied_by(Verdict::Ac));
        assert!(Expected::RuntimeError.satisfied_by(Verdict::Mle));
        assert!(Expected::Incorrect.satisfied_by(Verdict::Wa));
        assert!(Expected::Incorrect.satisfied_by(Verdict::Rte));
        assert!(!Expected::Incorrect.satisfied_by(Verdict::Tle));
        assert!(!Expected::Accepted.satisfied_by(Verdict::Ce));
        assert!(!Expected::WrongAnswer.satisfied_by(Verdict::Ce));
    }
}
