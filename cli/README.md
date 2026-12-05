# mietc

mietc prepares an ICPC-style problem for DOMjudge. It compiles everything,
generates the test data with [tcframe](https://tcframe.toki.id), runs your
input verifier, and grades each solution, showing its time and whether it got
the verdict you expected. It runs on Linux and Windows.

## Install

On Debian or Ubuntu, download `mietc_<version>_amd64.deb` from the GitHub
release and run `sudo apt install ./mietc_<version>_amd64.deb`.

On Windows, download `mietc-x86_64-pc-windows-msvc.zip` and put `mietc.exe`
somewhere on your PATH.

mietc doesn't install compilers. Install the ones your problems use: `g++`
for C++ (MinGW-w64 on Windows; w64devkit works), `gcc` for C, and Python for
`verifier.py` and Python solutions. tcframe generators are C++, so you need
`g++` in any case.

You don't need to set `TCFRAME_HOME` or any other variable. The tcframe
headers are built into the mietc binary.

## A problem folder

mietc works on one problem folder at a time. This is the default layout, and
`mietc init` creates it for you:

```
<slug>/
  config.json      limits, sample count, expected verdicts
  spec.cpp         tcframe generator
  solution.cpp     model solution (.cpp, .c or .py)
  scorer.cpp       optional output checker (tcframe scorer: prints AC or WA);
                   without it mietc uses a built-in one that compares
                   whitespace-separated tokens
  communicator.cpp interactive problems only ("interactive": true)
  verifier.py      reads one input on stdin, crashes if it is invalid
  samples/         sample_1.in, sample_1.out, ...
  solutions/       other solutions (see below)
```

mietc writes only `tc/` (test data, same as tcframe) and `.mietc/` (builds and
outputs, ignored by git through its own `.gitignore`). `init` and `sync` are
the only commands that write tracked files.

## Commands

Commands work on the problem folder given as their last argument (default:
the current folder). `compile` and `grade` take it as `--path <folder>`,
because their first argument is the target or the solution file.

| Command | What it does |
|---|---|
| `mietc init <slug>` | Create a new problem folder (and `mietc.yaml` if none is found above). |
| `mietc compile [all\|spec\|solution\|scorer\|communicator\|solutions]` | Compile with the flags from `mietc.yaml`; cached. |
| `mietc gen` | Build tcframe from `spec.cpp`, generate `tc/`, check `samples/` against the model solution. Skipped when nothing changed. |
| `mietc verify` | Run `verifier.py` on every sample and `tc/` input. |
| `mietc grade [file]` | Grade one solution (default: the model) on every test, with time and memory per test. |
| `mietc grade-alt [--full]` | Grade the model and every file in `solutions/`; one table; exit code 1 if any solution's verdict differs from what is expected. `--full` runs every test and lists each one. |
| `mietc sync` | Add `solutions/` files to `config.json` using their folder or name; report conflicts and missing files. |
| `mietc check` | Portability check (see below). |
| `mietc config --init` | Write a default `mietc.yaml`, with comments, into the current folder (or the folder given). |
| `mietc config` | Show the resolved settings, tools, versions and where the tcframe headers are (point your editor's include path there). |

Global options: `--color auto|always|never` (also honours `NO_COLOR`),
`--jobs N` (solutions graded in parallel).

```
$ mietc grade-alt
solution                 expected  got             max time  max mem  status
solution.cpp             AC        AC              0.09s     22MB     ok
ac/owmicron.cpp          AC        AC              0.36s     100MB    ok
tle/vector-overflow.cpp  TLE       WA on tc_1_7    0.12s     12MB     MISMATCH
time limit 1.0s · slowest AC 0.36s (2.8x headroom)
```

AC is green, WA red, everything else yellow.

## Expected verdicts

For each file in `solutions/` (C++, C or Python), the first rule that matches:

1. An entry in `config.json` `solutions` with the same `filename`
   (path relative to `solutions/`).
2. The folder it is in: `solutions/ac/`, `wa/`, `tle/`, `rte/`, `incorrect/`.
3. The first verdict word in its file name, split on `_` and `-`:
   `ac`, `wa`, `tle`, `rte`, `inc` (`wa_greedy.cpp`, `tle-quadratic.cpp`,
   `alt-solution_vector_wa-gpt.cpp`).
4. Otherwise it is run and shown with expected `?` (never a mismatch).

| Expected (`config.json`) | Satisfied by |
|---|---|
| `ACCEPTED` | AC |
| `WRONG_ANSWER` | WA |
| `TIME_LIMIT_EXCEEDED` | TLE |
| `RUNTIME_ERROR` | RTE, MLE |
| `INCORRECT_SOLUTION` | WA, RTE, MLE |
| `DO_NOT_RUN` | not run (`skipped`) |

A compile error satisfies nothing.

## How solutions are judged

- The CPU time limit is `time_limit_ms`, multiplied by
  `python.time_multiplier` for Python. There is also a wall-clock limit of
  2 × the time limit + 1 s, so a program that sleeps still gets TLE.
- A program whose peak memory goes over `memory_limit_mb` gets MLE.
- Output over 256 MB counts as WA, so a runaway print loop can't fill your
  disk.
- On Windows, solutions are linked with a stack as large as the memory limit,
  like on the judge. MinGW's default 1 MB would crash deep recursion.
- `scorer.cpp` judges the output. If there isn't one, mietc's built-in scorer
  compares whitespace-separated tokens. The same scorer checks the samples
  during `gen`.
- A solution stops at its first failing test unless you pass `--full`.
- Timings get noisier as you add parallel jobs. Use `--jobs 1` when you care
  about exact numbers.

## Portability check

Setters don't all use the same OS, and the judge runs Linux. Before compiling
anything, mietc scans the source for code that would break on another machine.
It does this on every OS, so a Windows user sees the Linux failure locally.

These are errors, and the solution shows up as `CE (portability)`:

- include names with the wrong case, like `<Vector>`
- Windows-only headers and functions: `windows.h`, `conio.h`, `_getch`,
  `__int64`, `scanf_s`, `#pragma comment`
- Linux-only headers that MinGW doesn't ship (`sys/resource.h`, `termios.h`
  and a few more), but only in `spec.cpp`, `scorer.cpp` and
  `communicator.cpp`, since every setter has to compile those
- Windows-only Python modules: `msvcrt`, `winreg`, `winsound`

These are only warnings: a plain `long` (32 bits on Windows, 64 on Linux),
`%I64d`, `system("pause")` and `fflush(stdin)`.

End a line with `// mietc: allow` to skip it.

## `mietc.yaml`

Optional. mietc uses the nearest `mietc.yaml` above the problem folder, then
`<problem>/mietc.yaml`, then command-line flags; each key overrides the one
before. Unknown keys are an error, to catch typos.

Put one next to your problem folders so they all share it. `mietc config
--init` writes this default file, which you can then edit:

```yaml
# mietc settings for every problem folder below this directory.
# A problem folder can have its own mietc.yaml to override any key here.

cpp:
  compiler: g++
  # solution.cpp and solutions/**: match your DOMjudge C++ language settings.
  solution:
    flags: [-std=gnu++20, -O2, -Wall, -pipe]
  # scorer.cpp and communicator.cpp.
  scorer:
    flags: [-std=c++23, -O1, -Wall, -pedantic]
  # spec.cpp (the tcframe generator); does not need to match the judge.
  spec:
    flags: [-std=c++20, -O2]

c:
  compiler: gcc
  solution:
    flags: [-std=gnu11, -O2, -Wall, -pipe, -lm]

python:
  command: python3       # Windows default: py
  time_multiplier: 1     # Python solutions get time_limit_ms x this

grade:
  # jobs: 4              # solutions graded in parallel (default: half the CPUs, at most 4);
                         # more jobs = noisier timings

check:
  warnings: true         # show portability warnings (e.g. plain `long`)
```

A per-problem file only needs the keys it changes, for example a problem
whose judge gives Python twice the time:

```yaml
python:
  time_multiplier: 2
```

| Key | Default | Meaning |
|---|---|---|
| `cpp.compiler` | `g++` | C++ compiler (name on PATH or path) |
| `cpp.solution.flags` | `[-std=gnu++20, -O2, -Wall, -pipe]` | model + `solutions/`; match DOMjudge |
| `cpp.scorer.flags` | `[-std=c++23, -O1, -Wall, -pedantic]` | `scorer.cpp`, `communicator.cpp` |
| `cpp.spec.flags` | `[-std=c++20, -O2]` | `spec.cpp` |
| `c.compiler` | `gcc` | C compiler |
| `c.solution.flags` | `[-std=gnu11, -O2, -Wall, -pipe, -lm]` | C solutions |
| `python.command` | `python3` (Windows: `py`) | Python interpreter |
| `python.time_multiplier` | `1` | time limit factor for Python |
| `grade.jobs` | half the CPUs, at most 4 | solutions graded in parallel |
| `check.warnings` | `true` | show portability warnings |

## tcframe compatibility

`spec.cpp` is plain tcframe; a folder prepared with mietc still builds with
`tcframe build`. mietc bundles this repository's tcframe (`cpp/`), which adds
a Windows implementation of tcframe's OS layer so generation runs natively on
Windows.
