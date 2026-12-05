---
title: Python generators
description: Write tcframe test case generators in Python instead of C++, with the same API.
---

`tcframe-python` lets you write the generator in Python instead of C++. The
API follows the C++ one closely, so the rest of
[Writing a generator](/generator/) still applies. It's meant for problem
setters who would rather not write C++.

The spec itself runs as a Python script, with nothing to compile. Your
solution is still a normal native executable.

Compared to a C++ spec you get:

- Python integers, so `10**1000` works without overflow tricks.
- The whole Python standard library for building test data.
- The same behaviour on Windows, Linux and macOS.
- A one-line install: `pip install tcframe`.

## Install

```bash
pip install tcframe
# or
uv add tcframe
```

Requires Python ≥ 3.10.

## Quick start

Create a `spec.py` next to your compiled solution:

```python
from tcframe import *

class ProblemSpec(BaseProblemSpec):
    A: int
    B: int
    result: int

    def InputFormat(self):
        LINE(self.A, self.B)

    def OutputFormat(self):
        LINE(self.result)

    def Constraints(self):
        CONS(lambda: 1 <= self.A <= 1000)
        CONS(lambda: 1 <= self.B <= 1000)

class TestSpec(BaseTestSpec):
    def SampleTestCase1(self):
        self.Input(["2 8"])
        self.Output(["10"])

    def TestCases(self):
        CASE(A=1, B=1)
        CASE(A=1000, B=1000)
        CASE(A=rnd.nextInt(1, 1000), B=rnd.nextInt(1, 1000))
        # Python big ints work natively:
        CASE(A=10**500, B=10**500)

tcframe.run(ProblemSpec, TestSpec)
```

Run it:

```bash
python spec.py
```

This writes the `.in` files to `tc/`, then runs `./solution` on each one to
produce the matching `.out` files.

## API overview

| Symbol                               | Purpose                                                                                                    |
| ------------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| `BaseProblemSpec`                    | Base class. Declare variables as type annotations and implement `InputFormat`, `OutputFormat`, `Constraints` |
| `BaseTestSpec`                       | Base class. Implement `SampleTestCaseN` and `TestCases` (or `TestGroupN`)                                  |
| `LINE(a, b, ...)`                    | Write space-separated values on one line                                                                   |
| `LINES(vec) % SIZE(n)`               | Write one value per line                                                                                   |
| `GRID(mat) % SIZE(r, c)`             | Write a 2-D matrix, space-separated rows                                                                   |
| `EMPTY_LINE()`                       | Write a blank line                                                                                         |
| `CONS(lambda: expr)`                 | Declare a constraint, checked on every test case                                                           |
| `CASE(A=1, B=2)`                     | Declare a test case by assigning variable values                                                           |
| `rnd.nextInt(lo, hi)`                | Random integer in [lo, hi] (inclusive)                                                                     |
| `rnd.nextDouble(lo, hi)`             | Random float in [lo, hi]                                                                                   |
| `tcframe.run(ProblemSpec, TestSpec)` | Entry point; call it at the bottom of `spec.py`                                                            |

## Options

```python
tcframe.run(
    ProblemSpec,
    TestSpec,
    seed=42,               # random seed (default 0)
    output_dir='tc',       # output directory (default 'tc')
    solution='./solution', # solution command (default './solution')
)
```

## Examples

The [`python/examples/`](https://github.com/mie-intel/mietc/tree/master/python/examples) folder has three working problems:

| Folder | What it shows |
| --- | --- |
| [`aplusb/`](https://github.com/mie-intel/mietc/tree/master/python/examples/aplusb) | A+B with constraints and random test cases |
| [`aplusb_multi/`](https://github.com/mie-intel/mietc/tree/master/python/examples/aplusb_multi) | Multiple test cases per file (`MultipleTestCasesConfig`) |
| [`distinct/`](https://github.com/mie-intel/mietc/tree/master/python/examples/distinct) | Subtasks, and grading that detects TLE and MLE |

Each one has a `spec.py` and one or more C++ solutions. To run one:

```bash
cd python/examples/aplusb
make          # compiles the solution
python spec.py
```

The test cases end up in `tc/` next to the spec.

## Known gaps

- Interactive problems don't work on Windows yet. The solution and the
  communicator talk over file descriptors 3 and 4, which Windows doesn't have.
  The fix is to use the protocol C++ tcframe documents: the communicator gets
  the input file as `argv[1]`, talks to the solution over stdin/stdout and
  prints `AC` or `WA` to stderr. Plain pipes work everywhere, and existing C++
  tcframe communicators would work unchanged. It also fixes a bug: right now a
  communicator that prints `WA` still gets the solution graded as AC.
- Test coverage is thin. `tests/test_basic.py` has 28 tests, and 2 of them
  currently fail.

## Changelog

| Version | Changes |
| --- | --- |
| 0.1.2 | Solutions and scorers run the same way on Windows, Linux and macOS (`./solution` also finds `solution.exe` on Windows). A missing, non-executable or wrong-OS solution now stops with a clear error and a compile hint instead of failing every test case with exit code 127. Failed test cases show the solution's stderr. Crashes without a memory limit are reported by signal name (e.g. `SIGSEGV`) instead of "memory limit exceeded". |
| 0.1.1 | Added this README. |
| 0.1.0 | Initial version. |
