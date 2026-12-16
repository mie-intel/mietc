mod common;
use common::*;
use std::fs;
use std::path::PathBuf;

/// Where the JDK is: `Some(None)` when javac is on PATH, `Some(Some(bin))` for
/// JAVA_HOME/bin, None (the test is skipped) without one: a JRE has no javac.
fn jdk() -> Option<Option<PathBuf>> {
    let exe = if cfg!(windows) { "javac.exe" } else { "javac" };
    if std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(exe).is_file())) {
        return Some(None);
    }
    let bin = PathBuf::from(std::env::var_os("JAVA_HOME")?).join("bin");
    bin.join(exe).is_file().then_some(Some(bin))
}

/// The aplusb fixture with only the given Java solutions in solutions/, set up to find the JDK.
fn java_problem(jdk: &Option<PathBuf>, files: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf) {
    let (t, dir) = problem("aplusb");
    fs::remove_dir_all(dir.join("solutions")).unwrap();
    for (name, src) in files {
        let path = dir.join("solutions").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, src).unwrap();
    }
    if let Some(bin) = jdk {
        let (javac, java) = (bin.join("javac"), bin.join("java"));
        let yaml = format!("java:\n  compiler: '{}'\n  command: '{}'\n", javac.display(), java.display());
        fs::write(dir.join("mietc.yaml"), yaml).unwrap();
    }
    let mut config = fs::read_to_string(dir.join("config.json")).unwrap();
    config = config.replace("\"alt_tle.cpp\"", "\"none.cpp\"");
    fs::write(dir.join("config.json"), config).unwrap();
    (t, dir)
}

const SUM: &str = r#"import java.util.Scanner;

class Helper {
    static long add(long a, long b) { return a + b; }
}

class Main {
    public static void main(String[] args) {
        Scanner in = new Scanner(System.in);
        System.out.println(Helper.add(in.nextLong(), in.nextLong()));
    }
}
"#;

const OVERFLOW: &str = r#"import java.util.Scanner;

public class overflow {
    public static void main(String[] args) {
        Scanner in = new Scanner(System.in);
        int a = in.nextInt(), b = in.nextInt();
        System.out.println(a + b + 1);
    }
}
"#;

#[test]
fn java_solutions_are_graded() {
    let Some(jdk) = jdk() else { return };
    let (_t, dir) = java_problem(&jdk, &[("ac/sum.java", SUM), ("wa/overflow.java", OVERFLOW)]);
    let o = mietc(&dir).arg("grade-alt").output().unwrap();
    let out = stdout(&o);
    assert!(o.status.success(), "{out}{}", stderr(&o));
    let ac = out.lines().find(|l| l.starts_with("ac/sum.java ")).unwrap_or_else(|| panic!("{out}"));
    assert!(ac.contains(" ok"), "{ac}");
    let wa = out.lines().find(|l| l.starts_with("wa/overflow.java ")).unwrap_or_else(|| panic!("{out}"));
    assert!(wa.contains("WA") && wa.contains(" ok"), "{wa}");
}

#[test]
fn java_compile_is_cached_and_errors_are_ce() {
    let Some(jdk) = jdk() else { return };
    let (_t, dir) = java_problem(&jdk, &[("ac/sum.java", SUM)]);
    let o = mietc(&dir).args(["compile", "solutions"]).output().unwrap();
    assert!(stdout(&o).contains("compiled solutions/ac/sum.java"), "{}{}", stdout(&o), stderr(&o));
    let o = mietc(&dir).args(["compile", "solutions"]).output().unwrap();
    assert!(stdout(&o).contains("up to date solutions/ac/sum.java"), "{}", stdout(&o));

    fs::write(dir.join("solutions/ac/sum.java"), "class Main { not java }\n").unwrap();
    let o = mietc(&dir).args(["compile", "solutions"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("compile error: solutions/ac/sum.java"), "{}", stderr(&o));

    fs::write(dir.join("solutions/ac/sum.java"), "class Main { static void main(String[] a) {} }\n").unwrap();
    let o = mietc(&dir).args(["compile", "solutions"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("no 'main' found"), "{}", stderr(&o));
}

#[test]
fn java_needs_more_than_128mb() {
    let Some(jdk) = jdk() else { return };
    let (_t, dir) = java_problem(&jdk, &[("ac/sum.java", SUM)]);
    let config = fs::read_to_string(dir.join("config.json")).unwrap().replace("\"memory_limit_mb\": 256", "\"memory_limit_mb\": 128");
    fs::write(dir.join("config.json"), config).unwrap();
    let o = mietc(&dir).args(["compile", "solutions"]).output().unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("too small for Java"), "{}", stderr(&o));
}
