---
name: mietc
description: Prepare ICPC-style competitive programming problems for DOMjudge with the mietc CLI and its tcframe generator. Use this skill whenever the user works in a mietc problem folder (config.json + spec.cpp, solutions/, tc/, mietc.yaml) or asks to create a problem, write or fix a tcframe spec.cpp generator, add test cases, constraints or subtasks, write a model solution, scorer, communicator or verifier.py, grade solutions, check expected verdicts (AC/WA/TLE/RTE), or explain mietc output, even if they don't say "mietc" by name.
license: MIT
metadata:
  mietc-version: "0.4.0"
---

# mietc

mietc prepares one problem at a time for DOMjudge: a C++ generator (`spec.cpp`,
written with the tcframe API) produces the test data, a model solution produces
the expected outputs, and mietc grades every other solution under the problem's
limits, the way DOMjudge would. Run `mietc --version` first: this skill describes
mietc 0.4.0, and `mietc <command> --help` is the truth for the installed version.

## Where things are

A contest is usually a folder of problem folders, with one shared `mietc.yaml`:

```text
contest/
  mietc.yaml          compiler flags etc. for every problem below (optional)
  <slug>/             one problem
    config.json       limits, sample count, expected verdicts
    spec.cpp          the generator (tcframe)
    solution.cpp      model solution (.cpp, .c, .py, .java or .rs)
    scorer.cpp        optional output checker
    communicator.cpp  interactive problems only
    verifier.py       input checker
    samples/          sample_1.in, sample_1.out, ...
    solutions/        other solutions, foldered by expected verdict
    tc/               generated test data: never edit by hand
    .mietc/           builds and scratch output: ignore it
```

mietc treats a folder as a problem when it has both `config.json` and `spec.cpp`,
and it does not search upward: run commands inside the problem folder (not in
`solutions/`), or pass the folder (`--path <folder>` for `compile` and `grade`).

## The workflow

```bash
mietc init my-problem           # new empty problem (or: -t aplusb for a full example)
cd my-problem
# write spec.cpp, solution.cpp, samples/, verifier.py, solutions/...
mietc gen                       # build tc/ and check samples against the model
mietc verify                    # run verifier.py on every input
mietc grade-alt                 # grade every solution against its expected verdict
mietc sync                      # record solutions' expected verdicts in config.json
```

Work in that order, and fix each step before the next: `grade-alt` regenerates
`tc/` if needed, so a broken generator shows up as a generation failure, not as
wrong verdicts. Every command exits non-zero on failure; check the exit status
and read the message instead of guessing.

## Rules that save time

- **Generate, don't hand-write test data.** Add or change cases in `spec.cpp` and
  run `mietc gen`. Files in `tc/` are overwritten on the next run.
- **Constraints are checks.** Every `CONS(...)` in `spec.cpp` runs on every case;
  a case that breaks one fails generation with the case and the constraint. Copy
  the statement's constraints exactly, so the generator can't produce invalid data.
- **Samples live twice and must agree.** `samples/sample_<i>.in/.out` (count in
  `sample_cases` of config.json) are checked against the model solution by
  `mietc gen`, and the spec's `SampleTestCaseX()` hold the same text.
- **Expected verdicts come from where a solution is.** `solutions/ac/`, `wa/`,
  `tle/`, `rte/`, `incorrect/`, or a verdict word in the file name
  (`wa_greedy.cpp`, `tle-quadratic.py`), or an entry in config.json. A solution
  with no expected verdict is graded but can't mismatch; give every solution one.
- **A MISMATCH is the signal.** `grade-alt` exits 1 when a solution gets a verdict
  other than expected. Decide which is wrong: the solution, its expected verdict,
  the limits, or the tests (a wrong solution that passes means the tests are weak:
  add a case that breaks it).
- **Match the judge.** Solutions compile with DOMjudge's default flags; if the
  contest's DOMjudge differs (often `-std=gnu++20`), set it in `mietc.yaml`.
  `mietc config` shows the settings and tools in effect.
- **Don't fight portability errors.** `mietc check` reports code that won't build
  on the judge (Windows headers, wrong include case); fix the code, or end the
  line with `// mietc: allow` when it is intentional.

## Reading results

```text
solution          expected  got           max time  max mem  status
solution.cpp      AC        AC            0.09s     22MB     ok
alt_sol-wa.cpp    WA        WA on tc_1_2  0.04s     9MB      ok
tle/overflow.cpp  TLE       WA on tc_1_7  0.12s     12MB     MISMATCH
time limit 1.0s · slowest AC 0.36s (2.8x headroom)
```

"got" names the first failing test; `mietc grade <file>` shows every test of one
solution, and `grade-alt --full` runs all tests of all of them. Times are CPU
time. Aim for an accepted solution well under the limit (mietc warns above half)
and TLE solutions well over it, so the verdicts survive a slower judge.

## References

Read these when the task needs them:

- [references/commands.md](references/commands.md): every command, option and exit status.
- [references/problem-folder.md](references/problem-folder.md): config.json, expected verdicts, scorer, communicator and verifier protocols.
- [references/generator.md](references/generator.md): writing `spec.cpp`: I/O formats, constraints, subtasks, test groups, multi-case files, `rnd`.
- [references/configuration.md](references/configuration.md): `mietc.yaml` keys and how each language is compiled and run (C, C++, Python, Java, Rust).
- [references/troubleshooting.md](references/troubleshooting.md): what common failures mean and how to fix them.

The full documentation is at https://mietc.mieintel.dev.
