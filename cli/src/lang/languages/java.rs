//! Java solutions, run the way DOMjudge's default Java language (java_javac_detect) runs them:
//! the class with `public static void main(String[])` is the entry point, and the JVM
//! gets the memory limit minus 128MB as heap (64MB stack + 64MB for the JVM itself).

use std::fs;
use crate::lang::compile::{CompileError, Compiled, Program};
use crate::lang::{Language, toolchain};
use crate::project::config::ToolConfig;
use crate::project::problem::Problem;
use std::path::{Path, PathBuf};
use std::process::Command;
use sha2::{Digest, Sha256};


/// `MEMSTACK` in DOMjudge's java_javac_detect/run, in KB.
const STACK_KB: u64 = 65536;
/// `MEMJVM` in DOMjudge's java_javac_detect/run, in KB.
const JVM_KB: u64 = 65536;

/// JVM options DOMjudge passes for a memory limit, or why the limit is too small.
pub fn jvm_flags(memory_limit_mb: u64) -> Result<Vec<String>, String> {
    let total_kb = memory_limit_mb * 1024;
    let reserved = STACK_KB + JVM_KB;
    if total_kb <= reserved {
        return Err(format!(
            "memory_limit_mb {memory_limit_mb} is too small for Java: DOMjudge reserves {}MB for the JVM and its stack, leaving no heap",
            reserved / 1024
        ));
    }
    let heap = total_kb - reserved;
    Ok(vec![
        "-Dfile.encoding=UTF-8".into(),
        "-XX:+UseSerialGC".into(),
        format!("-Xss{STACK_KB}k"),
        format!("-Xms{heap}k"),
        format!("-Xmx{heap}k"),
    ])
}

/// The entry point among the `.class` files under `dir`: the first class, by name,
/// with a `public static void main(String[])`, as DOMjudge's DetectMain picks it.
pub fn detect_main(dir: &Path) -> Result<String, String> {
    let mut files = Vec::new();
    collect_classes(dir, &mut files);
    let mut classes: Vec<(String, bool)> = files
        .iter()
        .filter_map(|f| fs::read(f).ok())
        .filter_map(|bytes| parse(&bytes))
        .collect();
    classes.sort();
    classes
        .into_iter()
        .find(|(_, has_main)| *has_main)
        .map(|(name, _)| name)
        .ok_or_else(|| "no 'main' found in any class file (needs public static void main(String[] args))".into())
}

fn collect_classes(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_classes(&p, out);
        } else if p.extension().is_some_and(|x| x == "class") {
            out.push(p);
        }
    }
}

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.i..self.i + n)?;
        self.i += n;
        Some(s)
    }
    fn u1(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn u2(&mut self) -> Option<u16> {
        let s = self.take(2)?;
        Some(u16::from_be_bytes([s[0], s[1]]))
    }
    fn u4(&mut self) -> Option<u32> {
        let s = self.take(4)?;
        Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
    }
    /// Skip a field or method's attributes.
    fn skip_attributes(&mut self) -> Option<()> {
        for _ in 0..self.u2()? {
            self.u2()?;
            let len = self.u4()? as usize;
            self.take(len)?;
        }
        Some(())
    }
}

const ACC_PUBLIC: u16 = 0x0001;
const ACC_STATIC: u16 = 0x0008;

/// Class name (dotted) and whether it has `public static void main(String[])`.
fn parse(bytes: &[u8]) -> Option<(String, bool)> {
    let mut r = Reader { b: bytes, i: 0 };
    if r.u4()? != 0xCAFE_BABE {
        return None;
    }
    r.take(4)?; // minor, major version
    let count = r.u2()? as usize;
    // Constant pool: Utf8 text by index, and the name index of each Class entry.
    let mut utf8: Vec<Option<String>> = vec![None; count];
    let mut class_name: Vec<Option<u16>> = vec![None; count];
    let mut idx = 1;
    while idx < count {
        let tag = r.u1()?;
        match tag {
            1 => {
                let len = r.u2()? as usize;
                utf8[idx] = Some(String::from_utf8_lossy(r.take(len)?).into_owned());
            }
            7 => class_name[idx] = Some(r.u2()?),
            8 | 16 | 19 | 20 => {
                r.take(2)?;
            }
            15 => {
                r.take(3)?;
            }
            3 | 4 | 9 | 10 | 11 | 12 | 17 | 18 => {
                r.take(4)?;
            }
            5 | 6 => {
                r.take(8)?;
                idx += 1; // longs and doubles take two slots
            }
            _ => return None,
        }
        idx += 1;
    }
    let text = |i: u16| utf8.get(i as usize).and_then(|s| s.as_deref());
    r.u2()?; // access flags
    let this = r.u2()?;
    let name = text(*class_name.get(this as usize)?.as_ref()?)?.replace('/', ".");
    r.u2()?; // super class
    let interfaces = r.u2()? as usize;
    r.take(2 * interfaces)?;
    for _ in 0..r.u2()? {
        r.take(6)?;
        r.skip_attributes()?;
    }
    let mut has_main = false;
    for _ in 0..r.u2()? {
        let flags = r.u2()?;
        let (n, d) = (r.u2()?, r.u2()?);
        r.skip_attributes()?;
        if flags & (ACC_PUBLIC | ACC_STATIC) == ACC_PUBLIC | ACC_STATIC
            && text(n) == Some("main")
            && text(d) == Some("([Ljava/lang/String;)V")
        {
            has_main = true;
        }
    }
    Some((name, has_main))
}

/// javac into a folder of its own, then run the class with `main`, as DOMjudge does.
pub(in crate::lang) fn compile(problem: &Problem, src: &Path, name: &str, cfg: &ToolConfig) -> Result<Compiled, CompileError> {
    let javac = toolchain::find(&cfg.java.compiler, &format!("compile {name}"), "java.compiler").map_err(CompileError::Tool)?;
    let java = toolchain::find(&cfg.java.command, &format!("run {name}"), "java.command").map_err(CompileError::Tool)?;
    let jvm = jvm_flags(problem.config.memory_limit_mb).map_err(CompileError::Tool)?;
    let args = &cfg.java.solution.flags;

    let work = problem.work_dir().map_err(CompileError::Tool)?;
    let build = work.join("build");
    let classes = build.join(format!("{}_classes", name.replace(['/', '.'], "_")));
    fs::create_dir_all(&build).map_err(|e| CompileError::Tool(e.to_string()))?;

    let mut hasher = Sha256::new();
    hasher.update(fs::read(src).map_err(|e| CompileError::Tool(format!("{name}: {e}")))?);
    hasher.update(javac.to_string_lossy().as_bytes());
    for a in args {
        hasher.update(a.as_bytes());
        hasher.update([0]);
    }
    let hash = format!("{:x}", hasher.finalize());
    let hash_file = PathBuf::from(format!("{}.hash", classes.display()));
    let main_file = PathBuf::from(format!("{}.main", classes.display()));
    let program = |main: String| {
        let mut argv = vec![java.to_string_lossy().to_string()];
        argv.extend(jvm.iter().cloned());
        argv.extend(["-cp".into(), classes.to_string_lossy().to_string(), main]);
        Program { lang: Language::Java, argv }
    };
    if fs::read_to_string(&hash_file).ok().as_deref() == Some(hash.as_str()) {
        if let Ok(main) = fs::read_to_string(&main_file) {
            return Ok(Compiled { program: program(main), fresh: false });
        }
    }

    // Fresh folder: classes of an earlier version must not be picked as the entry point.
    let _ = fs::remove_file(&hash_file);
    let _ = fs::remove_dir_all(&classes);
    fs::create_dir_all(&classes).map_err(|e| CompileError::Tool(e.to_string()))?;
    let out = Command::new(&javac)
        .args(args)
        .arg("-d")
        .arg(&classes)
        .arg(src)
        .output()
        .map_err(|e| CompileError::Tool(format!("{}: {e}", javac.display())))?;
    if !out.status.success() {
        let log = String::from_utf8_lossy(&out.stderr).to_string() + &String::from_utf8_lossy(&out.stdout);
        return Err(CompileError::Failed { log });
    }
    let main = detect_main(&classes).map_err(|log| CompileError::Failed { log })?;
    fs::write(&main_file, &main).map_err(|e| CompileError::Tool(e.to_string()))?;
    fs::write(&hash_file, hash).map_err(|e| CompileError::Tool(e.to_string()))?;
    Ok(Compiled { program: program(main), fresh: true })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal class file: `class <name>` with one method.
    fn class_file(name: &str, method: &str, desc: &str, flags: u16) -> Vec<u8> {
        let mut b = vec![0xCA, 0xFE, 0xBA, 0xBE, 0, 0, 0, 65];
        let utf8 = |b: &mut Vec<u8>, s: &str| {
            b.push(1);
            b.extend((s.len() as u16).to_be_bytes());
            b.extend(s.as_bytes());
        };
        b.extend(7u16.to_be_bytes()); // pool count: entries 1..=6
        utf8(&mut b, name); // #1
        b.extend([7, 0, 1]); // #2 Class #1
        b.extend([5, 0, 0, 0, 0, 0, 0, 0, 1]); // #3-#4 Long
        utf8(&mut b, method); // #5
        utf8(&mut b, desc); // #6
        b.extend([0, 0x21, 0, 2, 0, 0, 0, 0, 0, 0]); // flags, this=#2, super, 0 interfaces, 0 fields
        b.extend([0, 1]); // 1 method
        b.extend(flags.to_be_bytes());
        b.extend([0, 5, 0, 6, 0, 1, 0, 5, 0, 0, 0, 2, 9, 9]); // name, desc, 1 attribute of 2 bytes
        b.extend([0, 0]); // class attributes
        b
    }

    #[test]
    fn parses_main() {
        let c = class_file("pkg/Main", "main", "([Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC);
        assert_eq!(parse(&c), Some(("pkg.Main".into(), true)));
    }

    #[test]
    fn main_must_be_public_static_void_string_array() {
        assert_eq!(parse(&class_file("A", "main", "([Ljava/lang/String;)V", ACC_STATIC)).unwrap().1, false);
        assert_eq!(parse(&class_file("A", "main", "([Ljava/lang/String;)V", ACC_PUBLIC)).unwrap().1, false);
        assert_eq!(parse(&class_file("A", "main", "()V", ACC_PUBLIC | ACC_STATIC)).unwrap().1, false);
        assert_eq!(parse(&class_file("A", "solve", "([Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC)).unwrap().1, false);
    }

    #[test]
    fn not_a_class_file() {
        assert_eq!(parse(b"hello"), None);
        assert_eq!(parse(&class_file("A", "main", "()V", 0)[..20]), None);
    }

    #[test]
    fn detect_picks_first_class_with_main() {
        let tmp = tempfile::tempdir().unwrap();
        let main = |n: &str| class_file(n, "main", "([Ljava/lang/String;)V", ACC_PUBLIC | ACC_STATIC);
        fs::write(tmp.path().join("Helper.class"), class_file("Helper", "f", "()V", ACC_STATIC)).unwrap();
        fs::write(tmp.path().join("Sol.class"), main("Sol")).unwrap();
        fs::write(tmp.path().join("Zed.class"), main("Zed")).unwrap();
        assert_eq!(detect_main(tmp.path()).unwrap(), "Sol");
        fs::remove_file(tmp.path().join("Sol.class")).unwrap();
        fs::remove_file(tmp.path().join("Zed.class")).unwrap();
        assert!(detect_main(tmp.path()).unwrap_err().contains("no 'main' found"));
    }

    #[test]
    fn jvm_flags_match_domjudge() {
        assert_eq!(
            jvm_flags(256).unwrap(),
            ["-Dfile.encoding=UTF-8", "-XX:+UseSerialGC", "-Xss65536k", "-Xms131072k", "-Xmx131072k"]
        );
        assert!(jvm_flags(128).unwrap_err().contains("too small for Java"));
    }
}
