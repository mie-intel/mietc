# mietc.yaml and languages

`mietc.yaml` is optional. mietc merges, later winning per key: built-in defaults,
the nearest `mietc.yaml` above the problem folder (the contest's), the problem's
own `mietc.yaml`, then command-line flags. Unknown keys are errors (typos get
caught). `mietc config` prints the result and where each file came from;
`mietc config --init` writes a commented default.

## Keys

| Key | Default | Used for |
|---|---|---|
| `cpp.compiler` | `g++` (macOS: Homebrew's newest `g++-NN`) | C++ compiler, a name on PATH or a path |
| `cpp.solution.flags` | `[-Wall, -O2, -pipe]` | C++ solutions (DOMjudge's default) |
| `cpp.scorer.flags` | `[-std=c++23, -O1, -Wall, -pedantic]` | scorer.cpp and communicator.cpp |
| `cpp.spec.flags` | `[-std=c++20, -O2]` | spec.cpp, the generator |
| `c.compiler` | `gcc` (macOS: Homebrew's newest `gcc-NN`) | C compiler |
| `c.solution.flags` | `[-Wall, -O2, -pipe, -lm]` | C solutions (DOMjudge's default) |
| `python.command` | `pypy3`, else `python3` (Windows: `py`) with a warning | Python solutions; verifier.py uses `python3` unless this is set |
| `python.time_multiplier` | `1` | Time limit factor for Python solutions |
| `rust.compiler` | `rustc` | Rust compiler |
| `rust.solution.flags` | `[--edition=2021, -O]` | Compiler flags for standalone Rust solutions |
| `rust.time_multiplier` | `1` | Time limit factor for Rust solutions |
| `java.compiler` | `javac` | Java compiler |
| `java.command` | `java` | JVM for Java solutions |
| `java.solution.flags` | `[-encoding, UTF-8]` | javac flags (DOMjudge's default) |
| `java.time_multiplier` | `1` | Time limit factor for Java solutions |
| `grade.jobs` | half the CPU cores, at most 4 | Solutions graded at once |
| `check.warnings` | `true` | Show portability warnings |

## Matching the judge

Solution flags are DOMjudge's defaults, so what compiles in mietc compiles on a
stock DOMjudge. Neither C nor C++ sets `-std`: the compiler's default applies
(GNU C++17 for g++ up to 15). If the contest's DOMjudge adds flags, copy them:

```yaml
cpp:
  solution:
    flags: [-Wall, -O2, -pipe, -std=gnu++20]
```

A time multiplier per language mirrors a judge that gives Python or Java more time:

```yaml
python:
  time_multiplier: 2
```

## How each language runs

- **C, C++**: compiled once and cached; solutions get a stack as large as the
  memory limit, as on the judge.
- **Python**: run under `pypy3` (what DOMjudge runs); without it, CPython with a
  one-time warning, so times look slower than the judge. A file that doesn't
  compile (syntax error, `return` outside a function) is CE.
- **Rust**: compile a standalone file with `rustc --edition=2021 -O` and run the binary directly.
- **Java**: `javac -encoding UTF-8`; the entry point is the class with
  `public static void main(String[] args)`, whatever the file is called (a
  `public class` must still match its file name, as javac requires). The JVM gets
  heap = memory limit − 128 MB, `-Xss64m` and SerialGC, as DOMjudge sets it, so
  Java needs a memory limit above 128 MB, and even a tiny program uses ~40 MB.

Time is CPU time against `time_limit_ms` × the language's multiplier; a wall
limit of 2 × limit + 1 s catches sleeping programs. Peak memory over the limit is
MLE; output over 256 MB is WA.
