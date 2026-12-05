# mietc

**mietc** is a toolkit for preparing competitive programming problems for
[DOMjudge](https://www.domjudge.org/): write a test case generator, generate
and verify the test data, and grade every solution — with timings and a check
that each solution gets the verdict you expect.

> mietc is a fork of [tcframe](https://github.com/ia-toki/tcframe) by
> [ia-toki](https://github.com/ia-toki). Test case generators are still plain
> tcframe specs; mietc adds the `mietc` CLI, native Windows support and a
> Python port on top.

## Core principles

1. **Works everywhere.** Linux and Windows, natively — no WSL, no extra scripts.
2. **One command.** The `mietc` CLI does everything: compile, generate, verify,
   grade.
3. **Install and go.** A single package (`.deb` or `.exe`). No environment
   variables, no shell profile edits; mietc never downloads compilers for you.
4. **Compatible with tcframe.** A problem prepared with mietc still builds with
   plain `tcframe`.

## Quick start

```
$ mietc init my-problem        # new problem folder from the template
$ cd my-problem
  ... write spec.cpp, solution.cpp, verifier.py, solutions/ ...
$ mietc gen                    # generate tc/ and check the samples
$ mietc verify                 # run verifier.py on every input
$ mietc grade-alt              # grade every solution against its expected verdict
solution                 expected  got             max time  max mem  status
solution.cpp             AC        AC              0.09s     22MB     ok
ac/owmicron.cpp          AC        AC              0.36s     100MB    ok
tle/vector-overflow.cpp  TLE       WA on tc_1_7    0.12s     12MB     MISMATCH
time limit 1.0s · slowest AC 0.36s (2.8x headroom)
```

Expected verdicts come from `config.json` or simply from where a solution
lives: `solutions/ac/`, `solutions/wa/`, `solutions/tle/`, `solutions/rte/`.
Before compiling, mietc also warns about code that compiles on one OS but not
on the judge (`<Vector>`, `conio.h`, plain `long`, ...).

See **[cli/README.md](cli/README.md)** for installation, every command, the
problem folder format and the `mietc.yaml` settings.

## Repository layout

| Folder | What it is |
|---|---|
| [`cli/`](cli/) | The `mietc` command-line tool (Rust). |
| [`cpp/`](cpp/) | tcframe, the C++ test case generation framework, with a Windows OS layer added. |
| [`python/`](python/) | Write tcframe specs in Python instead of C++. |
| [`web/`](web/) | tcframe documentation website. |

## Writing a generator

Generators are tcframe specs. A spec declares the input/output format, the
constraints and the test cases:

```cpp
#include <tcframe/spec.hpp>
using namespace tcframe;

class ProblemSpec : public BaseProblemSpec {
protected:
    int A, B, sum;

    void InputFormat()  { LINE(A, B); }
    void OutputFormat() { LINE(sum); }
    void GradingConfig() { TimeLimit(1); MemoryLimit(64); }
    void Constraints() {
        CONS(1 <= A && A <= 1000);
        CONS(1 <= B && B <= 1000);
    }
};

class TestSpec : public BaseTestSpec<ProblemSpec> {
protected:
    void SampleTestCase1() {
        Input({"2 8"});
        Output({"10"});
    }
    void TestCases() {
        CASE(A = 1, B = 1);
        CASE(A = rnd.nextInt(1, 1000), B = rnd.nextInt(1, 1000));
    }
};
```

An invalid case such as `CASE(A = 0, B = 1)` is reported with the constraint
it breaks. tcframe supports batch and interactive problems, subtasks, multiple
test cases per file and a random number helper. Full documentation:
https://tcframe.toki.id.

## Credits

mietc builds on [tcframe](https://github.com/ia-toki/tcframe) by ia-toki,
created by **Ashar Fuadi** and described in the IOI 2015 paper
[Introducing tcframe: A Simple and Robust Test Cases Generation Framework](https://ioinformatics.org/journal/v9_2015_57_73.pdf).
tcframe was inspired by [testlib](https://github.com/MikeMirzayanov/testlib)
by Mike Mirzayanov et al.

## License

MIT — see [LICENSE.txt](LICENSE.txt). The original tcframe copyright notice is
kept there.
