# mietc

mietc is a command-line tool for preparing ICPC-style problems for DOMjudge.
You write a test case generator, and mietc builds it, generates the test data,
runs your input validator, and grades all your solutions. For each solution
it shows the verdict, the running time, and whether that verdict is the one
you expected.

mietc started as a fork of [tcframe](https://github.com/ia-toki/tcframe) by
ia-toki and keeps its generator API, so existing tcframe generators work
unchanged.

## Principles

1. It runs natively on Linux and Windows. You don't need WSL or helper scripts.
2. Everything goes through the `mietc` command.
3. Installing it means installing one package (a `.deb` or an `.exe`). You
   don't set environment variables or edit your shell profile, and mietc
   never downloads a compiler behind your back.
4. A problem prepared with mietc still builds with plain tcframe.

## Quick start

```
$ mietc init my-problem
$ cd my-problem
  (write spec.cpp, solution.cpp, verifier.py and anything under solutions/)
$ mietc gen
$ mietc verify
$ mietc grade-alt
solution                 expected  got             max time  max mem  status
solution.cpp             AC        AC              0.09s     22MB     ok
ac/owmicron.cpp          AC        AC              0.36s     100MB    ok
tle/vector-overflow.cpp  TLE       WA on tc_1_7    0.12s     12MB     MISMATCH
time limit 1.0s · slowest AC 0.36s (2.8x headroom)
```

`gen` generates `tc/` and checks the samples against the model solution.
`verify` runs `verifier.py` on every input. `grade-alt` grades the model
solution and everything in `solutions/`, and exits with status 1 if any
solution gets a verdict other than the one it should.

A solution's expected verdict comes from `config.json`, or from the folder it
sits in (`solutions/ac/`, `solutions/wa/`, `solutions/tle/`, `solutions/rte/`).
mietc also scans the code before compiling it and complains about things that
compile on your machine but not on the judge, like `#include <Vector>`,
`conio.h` or a plain `long` that is only 32 bits on Windows.

Installation, the full command list, the problem folder format and the
`mietc.yaml` settings are documented in [cli/README.md](cli/README.md).

## Repository layout

| Folder               | What it is                                                                      |
| -------------------- | ------------------------------------------------------------------------------- |
| [`cli/`](cli/)       | The `mietc` command-line tool (Rust).                                           |
| [`cpp/`](cpp/)       | The C++ generator library: spec API, test data generation, Windows support.     |
| [`python/`](python/) | The same generator API in Python.                                               |
| [`web/`](web/)       | Documentation website for the generator API.                                    |

## Writing a generator

A generator is a C++ spec that declares the input/output format, the
constraints and the test cases. The headers keep the `tcframe` name so that
generators written for tcframe still compile:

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

If a case breaks a constraint, say `CASE(A = 0, B = 1)`, generation fails and
tells you which constraint. The library also handles interactive problems,
subtasks and multiple test cases per file. The API reference is at
https://tcframe.toki.id.

## Credits

mietc builds on [tcframe](https://github.com/ia-toki/tcframe) by ia-toki,
written by Ashar Fuadi and described in the IOI 2015 paper
[Introducing tcframe: A Simple and Robust Test Cases Generation Framework](https://ioinformatics.org/journal/v9_2015_57_73.pdf).
tcframe was inspired by [testlib](https://github.com/MikeMirzayanov/testlib)
by Mike Mirzayanov and others.

## License

MIT, see [LICENSE.txt](LICENSE.txt). The original tcframe copyright notice is
kept there.
