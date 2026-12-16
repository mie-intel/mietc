# Writing spec.cpp (tcframe)

`spec.cpp` declares the input/output variables and formats, the constraints, and
the test cases. `mietc gen` compiles it, checks every case against the
constraints, writes `tc/`, and runs the model solution for the outputs. The API is
tcframe's; a spec written for tcframe works unchanged. Full API:
https://mietc.mieintel.dev/generator/

## Contents

- [Skeleton](#skeleton)
- [I/O formats](#io-formats)
- [Constraints](#constraints)
- [Test cases](#test-cases)
- [Subtasks and test groups](#subtasks-and-test-groups)
- [Several cases per file (ICPC style)](#several-cases-per-file-icpc-style)
- [Style](#style)
- [Random numbers](#random-numbers)

## Skeleton

```cpp
#include <tcframe/spec.hpp>
using namespace tcframe;

class ProblemSpec : public BaseProblemSpec {
protected:
    int N;
    vector<int> A;
    long long answer;

    void InputFormat() {
        LINE(N);
        LINE(A % SIZE(N));
    }
    void OutputFormat() { LINE(answer); }
    void Constraints() {
        CONS(1 <= N && N <= 100000);
        CONS(eachElementOf(A).isBetween(1, 1000000000));
    }
};

class TestSpec : public BaseTestSpec<ProblemSpec> {
protected:
    void SampleTestCase1() {
        Input({"3", "1 2 3"});
        Output({"6"});
    }
    void BeforeTestCase() { A.clear(); }       // variables keep old values otherwise
    void TestCases() {
        CASE(N = 1, A = {1});
        CASE(N = 100000, randomArray());
    }
private:
    void randomArray() {
        for (int i = 0; i < N; i++) A.push_back(rnd.nextInt(1, 1000000000));
    }
};
```

Variables: scalars (`int`, `long long`, `double`, `char`, `string`), vectors
(`vector<T>`), matrices (`vector<vector<T>>`), all 0-indexed. Variables used
only by the output (like `answer`) are read from the model solution's output.

## I/O formats

| Macro | Means |
|---|---|
| `LINE(N, M)` | one line, space-separated; vectors need `% SIZE(n)`: `LINE(A % SIZE(N))`; an unsized vector may come last |
| `LINES(X, Y) % SIZE(N)` | N lines, one element of each vector per line; a jagged `vector<vector<T>>` may come last |
| `GRID(G) % SIZE(R, C)` | R×C matrix; `char` cells unseparated, others space-separated |
| `RAW_LINE(S)` / `RAW_LINES(S) % SIZE(N)` | strings with spaces, as-is |
| `EMPTY_LINE()` | an empty line |

Tokenized strings can't hold spaces; use the raw segments. Several possible
outputs: `OutputFormat1()` ... `OutputFormat5()` (valid if any matches).
`BeforeOutputFormat()` computes sizes the output format needs from the input.
Constants (a fixed word in the input) must be variables too.

## Constraints

`CONS(<predicate on input variables>)`, one per statement constraint. Helpers:
`valueOf(X).isBetween(lo, hi)`, `eachElementOf(V).isBetween(lo, hi)`, or your
own `bool` method (`CONS(isTree())`). A case that breaks one fails generation:

```text
aplusb_4  FAILED
  A = 0, B = 1
  * Does not satisfy constraints, on:
    - 1 <= A && A <= 1000
```

## Test cases

`CASE(N = 5, A = {1, 2, 3, 4, 5})`, assignments and calls to private `void`
methods that build data. Lifecycle per case: `BeforeTestCase()` → the `CASE`
body → `AfterTestCase()` (convert a helper representation, e.g. parent array to
edge lists) → print. Up to 25 `SampleTestCaseX()`, each with `Input({...})` and
`Output({...})` given line by line exactly as in the statement.

Good test sets: minimum and maximum of every bound, all-equal and all-distinct,
sorted and reverse-sorted, the worst case for slow solutions, and a case that
breaks each known wrong solution in `solutions/wa/`.

## Subtasks and test groups

Replace `Constraints()` with `Subtask1()`, `Subtask2()`, ... (up to 25), each with
its own `CONS` and optionally `Points(20)`. Replace `TestCases()` with
`TestGroup1()`, ... (up to 25); the first statement of each is
`Subtasks({1, 3})`, the subtasks every case in the group satisfies. Samples call
`Subtasks({...})` too. Shared constraints of every subtask can stay in
`Constraints()`. ICPC problems usually have one subtask with every constraint.
Files: `<slug>_<group>_<case>.in`.

## Several cases per file (ICPC style)

```cpp
int T;                                  // in ProblemSpec, not in InputFormat
void MultipleTestCasesConfig() {
    Counter(T);
    OutputPrefix("Case #%d: ");         // optional
}
void MultipleTestCasesConstraints() { CONS(1 <= T && T <= 20); }
```

Formats and cases describe one test case; mietc combines them per group with T
first. The solution reads T itself.

## Style

`StyleConfig()`: `CustomScorer()` for a custom scorer.cpp, `NoOutput()` when no
`.out` files are needed (usually with a scorer), `InteractiveEvaluator()` for
interactive problems (with communicator.cpp).

## Random numbers

`rnd` is seeded, so every run gives the same data: `rnd.nextInt(lo, hi)`,
`rnd.nextInt(n)` (0..n-1), `rnd.nextLongLong(lo, hi)`, `rnd.nextDouble(lo, hi)`,
`rnd.shuffle(v.begin(), v.end())` (not `std::random_shuffle`).
