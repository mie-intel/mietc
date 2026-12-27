//! Portability checker: finds code that compiles on one OS but not another
//! (or silently behaves differently), before any compiler sees it.

use std::fs;
use std::path::{Path, PathBuf};

use crate::lang::compile::Role;
use crate::lang::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub file: PathBuf,
    pub line: usize,
    pub severity: Severity,
    pub rule: &'static str,
    pub message: String,
    pub hint: &'static str,
}

const STD_HEADERS: &[&str] = &[
    // C++
    "algorithm", "any", "array", "atomic", "barrier", "bit", "bitset", "cassert", "cctype", "cerrno",
    "cfenv", "cfloat", "charconv", "chrono", "cinttypes", "climits", "clocale", "cmath", "codecvt",
    "compare", "complex", "concepts", "condition_variable", "coroutine", "csetjmp", "csignal", "cstdarg",
    "cstddef", "cstdint", "cstdio", "cstdlib", "cstring", "ctime", "cuchar", "cwchar", "cwctype", "deque",
    "exception", "execution", "expected", "filesystem", "format", "forward_list", "fstream", "functional",
    "future", "generator", "initializer_list", "iomanip", "ios", "iosfwd", "iostream", "istream",
    "iterator", "latch", "limits", "list", "locale", "map", "mdspan", "memory", "memory_resource", "mutex",
    "new", "numbers", "numeric", "optional", "ostream", "print", "queue", "random", "ranges", "ratio",
    "regex", "scoped_allocator", "semaphore", "set", "shared_mutex", "source_location", "span",
    "spanstream", "sstream", "stack", "stacktrace", "stdexcept", "stdfloat", "stop_token", "streambuf",
    "string", "string_view", "syncstream", "system_error", "thread", "tuple", "type_traits", "typeindex",
    "typeinfo", "unordered_map", "unordered_set", "utility", "valarray", "variant", "vector", "version",
    // C
    "assert.h", "complex.h", "ctype.h", "errno.h", "fenv.h", "float.h", "inttypes.h", "iso646.h",
    "limits.h", "locale.h", "math.h", "setjmp.h", "signal.h", "stdalign.h", "stdarg.h", "stdatomic.h",
    "stdbool.h", "stddef.h", "stdint.h", "stdio.h", "stdlib.h", "stdnoreturn.h", "string.h", "tgmath.h",
    "threads.h", "time.h", "uchar.h", "wchar.h", "wctype.h",
    // GCC
    "bits/stdc++.h", "bits/extc++.h",
];

const WINDOWS_HEADERS: &[&str] = &[
    "windows.h", "conio.h", "io.h", "direct.h", "process.h", "intrin.h", "tchar.h", "dos.h",
    "winsock2.h", "ws2tcpip.h",
];

/// Linux headers MinGW does not ship; only an error in files every setter must compile.
const LINUX_HEADERS: &[&str] = &[
    "sys/resource.h", "sys/wait.h", "sys/mman.h", "sys/ioctl.h", "sys/socket.h", "sys/select.h",
    "poll.h", "termios.h", "pwd.h", "dlfcn.h",
];

const WINDOWS_IDENTS: &[&str] = &[
    "_getch", "_kbhit", "__int64", "_popen", "sprintf_s", "scanf_s", "printf_s", "fscanf_s", "sscanf_s",
    "strcpy_s", "strcat_s",
];

const WINDOWS_PY_MODULES: &[&str] = &["msvcrt", "winreg", "winsound"];

const ALLOW: &str = "// mietc: allow";

impl Finding {
    /// `error solutions/a.cpp:3 include-case: <msg> (<hint>)`, path relative to `base`.
    pub fn render(&self, base: &Path) -> String {
        let kind = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let file = self.file.strip_prefix(base).unwrap_or(&self.file).to_string_lossy().replace('\\', "/");
        format!("{kind} {file}:{} {}: {} ({})", self.line, self.rule, self.message, self.hint)
    }
}

pub fn scan(path: &Path, role: Role, lang: Language) -> Vec<Finding> {
    match fs::read_to_string(path) {
        Ok(text) => scan_text(&text, path, path.parent(), role, lang),
        Err(_) => Vec::new(),
    }
}

pub fn scan_text(text: &str, file: &Path, dir: Option<&Path>, role: Role, lang: Language) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut push = |line: usize, severity, rule, message: String, hint| {
        out.push(Finding { file: file.to_path_buf(), line, severity, rule, message, hint })
    };
    let originals: Vec<&str> = text.lines().collect();
    let allowed = |line: usize| originals.get(line - 1).is_some_and(|l| l.trim_end().ends_with(ALLOW));

    if matches!(lang, Language::Java | Language::Rust) {
        return out;
    }
    if lang == Language::Python {
        for (i, l) in originals.iter().enumerate() {
            let code = l.split('#').next().unwrap_or("");
            let mut words = code.split_whitespace();
            if let (Some("import" | "from"), Some(module)) = (words.next(), words.next()) {
                let module = module.split(['.', ',']).next().unwrap_or("");
                if WINDOWS_PY_MODULES.contains(&module) && !allowed(i + 1) {
                    push(i + 1, Severity::Error, "windows-import", format!("module '{module}' exists only on Windows"), "remove it; DOMjudge runs Linux");
                }
            }
        }
        return out;
    }

    let (no_comments, code) = strip(text);
    let shared = matches!(role, Role::Spec | Role::Scorer | Role::Communicator);

    for (i, (nc, c)) in no_comments.lines().zip(code.lines()).enumerate() {
        let line = i + 1;
        if allowed(line) {
            continue;
        }
        let directive = c.trim_start().strip_prefix('#').map(str::trim_start);
        if let Some(d) = directive {
            if let Some(rest) = d.strip_prefix("include") {
                let rest_nc = nc.trim_start()[1..].trim_start()["include".len()..].trim();
                check_include(rest.trim(), rest_nc, dir, shared, line, &mut push);
            } else if d.starts_with("pragma") && d["pragma".len()..].trim_start().starts_with("comment") {
                push(line, Severity::Error, "windows-ident", "#pragma comment is MSVC-only".into(), "remove it");
            }
            continue;
        }
        let squashed: String = nc.chars().filter(|ch| !ch.is_whitespace()).collect();
        if nc.contains("%I64d") || nc.contains("%I64u") {
            push(line, Severity::Warning, "i64-format", "%I64d is a Windows printf format".into(), "use %lld / %llu");
        }
        if squashed.contains("system(\"pause\")") {
            push(line, Severity::Warning, "system-pause", "system(\"pause\") does nothing useful on Linux".into(), "remove it");
        }
        if squashed.contains("fflush(stdin)") {
            push(line, Severity::Warning, "fflush-stdin", "fflush(stdin) is undefined behaviour outside Windows".into(), "remove it");
        }
    }

    // Identifier rules over the whole file, so `long\nlong` still counts as long long.
    let tokens = identifiers(&code);
    for (k, &(word, line)) in tokens.iter().enumerate() {
        if allowed(line) {
            continue;
        }
        if WINDOWS_IDENTS.contains(&word) {
            push(line, Severity::Error, "windows-ident", format!("'{word}' exists only on Windows"), "use the standard equivalent");
        } else if word == "long" {
            let prev = k.checked_sub(1).map(|p| tokens[p].0);
            let next = tokens.get(k + 1).map(|t| t.0);
            if prev != Some("long") && !matches!(next, Some("long" | "double")) {
                push(line, Severity::Warning, "long-size", "'long' is 32-bit on Windows but 64-bit on Linux".into(), "use long long or int64_t");
            }
        }
    }
    out
}

fn check_include(
    angle_part: &str,
    quoted_part: &str,
    dir: Option<&Path>,
    shared: bool,
    line: usize,
    push: &mut impl FnMut(usize, Severity, &'static str, String, &'static str),
) {
    if let Some(name) = angle_part.strip_prefix('<').and_then(|r| r.split('>').next()) {
        let lower = name.to_ascii_lowercase();
        if WINDOWS_HEADERS.contains(&lower.as_str()) {
            push(line, Severity::Error, "windows-header", format!("<{name}> exists only on Windows"), "remove it; DOMjudge runs Linux");
        } else if shared && LINUX_HEADERS.contains(&lower.as_str()) {
            push(line, Severity::Error, "linux-header", format!("<{name}> is missing on Windows (MinGW)"), "teammates on Windows cannot compile this file");
        } else if !STD_HEADERS.contains(&name) && !name.starts_with("ext/") {
            if let Some(real) = STD_HEADERS.iter().find(|h| h.eq_ignore_ascii_case(name)) {
                push(line, Severity::Error, "include-case", format!("<{name}> must be written <{real}>"), "Linux file names are case-sensitive");
            }
        }
    } else if let (Some(name), Some(dir)) = (quoted_part.strip_prefix('"').and_then(|r| r.split('"').next()), dir) {
        let path = dir.join(name);
        let (Some(parent), Some(file)) = (path.parent(), path.file_name()) else { return };
        let Ok(entries) = fs::read_dir(parent) else { return };
        let names: Vec<String> = entries.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        let file = file.to_string_lossy();
        if !names.iter().any(|n| *n == file) {
            if let Some(real) = names.iter().find(|n| n.eq_ignore_ascii_case(&file)) {
                push(line, Severity::Error, "include-case", format!("\"{name}\" is named {real} on disk"), "Linux file names are case-sensitive");
            }
        }
    }
}

/// Returns (text without comments, text without comments and string/char literal contents).
/// Both keep the original line structure.
fn strip(text: &str) -> (String, String) {
    #[derive(PartialEq)]
    enum S { Code, Line, Block, Str(char) }
    let (mut nc, mut code) = (String::new(), String::new());
    let mut state = S::Code;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        let next = chars.get(i + 1).copied();
        let mut emit = |a: char, b: char| { nc.push(a); code.push(b); };
        match state {
            S::Code => {
                if ch == '/' && next == Some('/') { state = S::Line; emit(' ', ' '); }
                else if ch == '/' && next == Some('*') { state = S::Block; emit(' ', ' '); emit(' ', ' '); i += 1; }
                else if ch == '"' || ch == '\'' { state = S::Str(ch); emit(ch, ch); }
                else { emit(ch, ch); }
            }
            S::Line => {
                if ch == '\n' { state = S::Code; emit('\n', '\n'); } else { emit(' ', ' '); }
            }
            S::Block => {
                if ch == '*' && next == Some('/') { state = S::Code; emit(' ', ' '); emit(' ', ' '); i += 1; }
                else if ch == '\n' { emit('\n', '\n'); } else { emit(' ', ' '); }
            }
            S::Str(q) => {
                if ch == '\\' && next.is_some() {
                    emit(ch, ' ');
                    let n = next.unwrap();
                    emit(n, if n == '\n' { '\n' } else { ' ' });
                    i += 1;
                } else if ch == q || ch == '\n' { state = S::Code; emit(ch, ch); }
                else { emit(ch, ' '); }
            }
        }
        i += 1;
    }
    (nc, code)
}

/// Identifiers with their 1-based line numbers.
fn identifiers(code: &str) -> Vec<(&str, usize)> {
    let mut out = Vec::new();
    for (i, l) in code.lines().enumerate() {
        let bytes = l.as_bytes();
        let mut j = 0;
        while j < bytes.len() {
            if bytes[j].is_ascii_alphabetic() || bytes[j] == b'_' {
                let start = j;
                while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') { j += 1; }
                out.push((&l[start..j], i + 1));
            } else if bytes[j].is_ascii_digit() {
                while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') { j += 1; }
            } else {
                j += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lang::compile::Role;
    use crate::lang::Language::{Cpp, Python};

    fn scan_src(text: &str, role: Role, lang: Language) -> Vec<Finding> {
        scan_text(text, Path::new("x.cpp"), None, role, lang)
    }

    fn has(f: &[Finding], rule: &str) -> bool {
        f.iter().any(|x| x.rule == rule)
    }

    #[test]
    fn include_case_mismatch() {
        let f = scan_src("#include <Vector>\n", Role::Solution, Cpp);
        assert_eq!(f.len(), 1);
        assert_eq!(f[0].rule, "include-case");
        assert_eq!(f[0].severity, Severity::Error);
        assert_eq!(f[0].line, 1);
    }

    #[test]
    fn correct_includes_are_fine() {
        assert!(scan_src("#include <vector>\n#include <bits/stdc++.h>\n#include<cstdio>\n#include <ext/pb_ds/assoc_container.hpp>\n", Role::Solution, Cpp).is_empty());
    }

    #[test]
    fn bits_case_mismatch() {
        assert_eq!(scan_src("#include <Bits/stdc++.h>", Role::Solution, Cpp)[0].rule, "include-case");
    }

    #[test]
    fn quoted_include_disk_case() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join("Helper.h"), "").unwrap();
        let f = scan_text("#include \"helper.h\"\n", &tmp.path().join("a.cpp"), Some(tmp.path()), Role::Solution, Cpp);
        assert!(has(&f, "include-case"), "{f:?}");
        let ok = scan_text("#include \"Helper.h\"\n", &tmp.path().join("a.cpp"), Some(tmp.path()), Role::Solution, Cpp);
        assert!(ok.is_empty());
    }

    #[test]
    fn windows_header_and_ident() {
        let f = scan_src("#include <conio.h>\nint main(){_getch(); __int64 x;}\n", Role::Solution, Cpp);
        assert!(has(&f, "windows-header"));
        assert_eq!(f.iter().filter(|x| x.rule == "windows-ident").count(), 2);
        assert!(has(&scan_src("#include <Windows.h>", Role::Solution, Cpp), "windows-header"));
        assert!(has(&scan_src("#pragma comment(lib, \"x\")", Role::Solution, Cpp), "windows-ident"));
    }

    #[test]
    fn own_getch_function_is_fine() {
        assert!(scan_src("inline char getch() { return getchar(); }", Role::Solution, Cpp).is_empty());
    }

    #[test]
    fn linux_header_only_for_shared_files() {
        assert!(has(&scan_src("#include <sys/resource.h>", Role::Scorer, Cpp), "linux-header"));
        assert!(has(&scan_src("#include <termios.h>", Role::Spec, Cpp), "linux-header"));
        assert!(scan_src("#include <sys/resource.h>", Role::Solution, Cpp).is_empty());
    }

    #[test]
    fn long_warning_not_long_long() {
        let f = scan_src("long a; long long b; long double c; unsigned long long d;", Role::Solution, Cpp);
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].severity, Severity::Warning);
        assert_eq!(f[0].rule, "long-size");
    }

    #[test]
    fn format_and_pause_warnings() {
        let f = scan_src("printf(\"%I64d\", x); system(\"pause\"); fflush(stdin);", Role::Solution, Cpp);
        assert!(has(&f, "i64-format") && has(&f, "system-pause") && has(&f, "fflush-stdin"), "{f:?}");
        assert!(f.iter().all(|x| x.severity == Severity::Warning));
    }

    #[test]
    fn ignores_comments_and_strings() {
        assert!(scan_src("// _getch() long\n/* __int64\n long */ const char* s = \"long _getch\";\n", Role::Solution, Cpp).is_empty());
    }

    #[test]
    fn allow_marker() {
        assert!(scan_src("long x; // mietc: allow", Role::Solution, Cpp).is_empty());
    }

    #[test]
    fn python_windows_imports() {
        assert!(has(&scan_src("import msvcrt", Role::Solution, Python), "windows-import"));
        assert!(has(&scan_src("from winreg import x", Role::Solution, Python), "windows-import"));
        assert!(scan_src("# import msvcrt\nimport sys", Role::Solution, Python).is_empty());
    }
}
