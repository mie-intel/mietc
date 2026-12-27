---
title: Configuration
description: Compiler flags and other settings in mietc.yaml.
sidebar:
  order: 5
---

`mietc.yaml` is optional. mietc reads the nearest one above the problem folder, then the one inside it, then the command-line flags. Each overrides the one before, so a problem's own file only needs the keys it changes. An unknown key is an error, which catches typos.

Create the shared file next to your problem folders:

```bash
mietc config --init
```

It writes this, which you can then edit:

```yaml
# mietc settings for every problem folder below this directory.
# A problem folder can have its own mietc.yaml to override any key here.

cpp:
  # compiler: g++      # default: g++ (macOS: Homebrew's newest g++-NN)
  # solution.cpp and solutions/**: DOMjudge's default C++ language, which runs
  #   g++ -x c++ -Wall -O2 -static -pipe
  # (no -std, so the compiler's own default; -static only changes linking).
  # If your contest's DOMjudge adds flags (often -std=gnu++20), add them here.
  solution:
    flags: [-Wall, -O2, -pipe]
  # scorer.cpp and communicator.cpp.
  scorer:
    flags: [-std=c++23, -O1, -Wall, -pedantic]
  # spec.cpp (the tcframe generator); does not need to match the judge.
  spec:
    flags: [-std=c++20, -O2]

c:
  # compiler: gcc      # default: gcc (macOS: Homebrew's newest gcc-NN)
  # DOMjudge's default C language: gcc -x c -Wall -O2 -static -pipe ... -lm
  solution:
    flags: [-Wall, -O2, -pipe, -lm]

python:
  # command: pypy3     # default: pypy3, as DOMjudge runs it; python3 (Windows: py)
                       # with a warning when pypy3 is missing. verifier.py uses python3.
  time_multiplier: 1     # Python solutions get time_limit_ms x this

rust:
  compiler: rustc
  solution:
    flags: [--edition=2021, -O]
  time_multiplier: 1

java:
  # compiler: javac    # default: javac
  # command: java      # default: java
  # DOMjudge's default Java language: javac -encoding UTF-8, then runs the class
  # with `public static void main(String[])` using
  #   java -Dfile.encoding=UTF-8 -XX:+UseSerialGC -Xss64m -Xms<heap> -Xmx<heap>
  # where heap = memory_limit_mb - 128MB (mietc adds these run flags itself).
  solution:
    flags: [-encoding, UTF-8]
  time_multiplier: 1     # Java solutions get time_limit_ms x this

grade:
  # jobs: 4              # solutions graded in parallel (default: half the CPUs, at most 4);
                         # more jobs = noisier timings

check:
  warnings: true         # show portability warnings (e.g. plain `long`)
```

A per-problem override, for a problem whose judge gives Python twice the time:

```yaml
python:
  time_multiplier: 2
```

## Matching your judge

The solution flags are DOMjudge's own defaults for each language, so a solution that compiles in mietc compiles on a stock DOMjudge. Contests often change them. Check the compile script of each language in your DOMjudge (Executables in the admin pages) and copy its flags into `mietc.yaml`. For example, if your judge's C++ adds `-std=gnu++20`:

```yaml
cpp:
  solution:
    flags: [-Wall, -O2, -pipe, -std=gnu++20]
```

mietc leaves out `-static`, which only changes how the program is linked and fails on macOS, and `-x c++` / `-x c`, since the file extension already tells the compiler the language.

## Keys

| Key | Default | Used for |
|---|---|---|
| `cpp.compiler` | `g++` (macOS: Homebrew's newest `g++-NN`) | The C++ compiler: a name on your PATH or a full path |
| `cpp.solution.flags` | `[-Wall, -O2, -pipe]` | C++ solutions; DOMjudge's default |
| `cpp.scorer.flags` | `[-std=c++23, -O1, -Wall, -pedantic]` | The scorer and the communicator |
| `cpp.spec.flags` | `[-std=c++20, -O2]` | The generator |
| `c.compiler` | `gcc` (macOS: Homebrew's newest `gcc-NN`) | The C compiler |
| `c.solution.flags` | `[-Wall, -O2, -pipe, -lm]` | C solutions; DOMjudge's default |
| `python.command` | `pypy3`, else `python3` (Windows: `py`) with a warning | The interpreter for Python solutions; verifier.py uses `python3` unless this is set |
| `python.time_multiplier` | `1` | Time limit factor for Python solutions |
| `rust.compiler` | `rustc` | Rust compiler |
| `rust.solution.flags` | `[--edition=2021, -O]` | Compiler flags for standalone Rust solutions |
| `rust.time_multiplier` | `1` | Time limit factor for Rust solutions |
| `java.compiler` | `javac` | The Java compiler |
| `java.command` | `java` | The JVM that runs Java solutions |
| `java.solution.flags` | `[-encoding, UTF-8]` | javac flags for Java solutions; DOMjudge's default |
| `java.time_multiplier` | `1` | Time limit factor for Java solutions |
| `grade.jobs` | half the CPU cores, at most 4 | Solutions graded at once |
| `check.warnings` | `true` | Show portability warnings |

Run `mietc config` in a problem folder to see the values in effect and the files they came from.
