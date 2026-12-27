# The problem folder

## config.json

```json
{
  "code": "A",
  "title": "A Plus B",
  "memory_limit_mb": 256,
  "time_limit_ms": 1000,
  "sample_cases": 2,
  "solutions": [
    { "filename": "greedy.cpp", "verdict": "WRONG_ANSWER" }
  ],
  "interactive": false
}
```

mietc reads `memory_limit_mb` and `time_limit_ms` (required), `sample_cases`,
`solutions` and `interactive`, and leaves every other key alone (upload tooling
can keep its own keys here). The limits here are the ones mietc and DOMjudge use;
`TimeLimit()`/`MemoryLimit()` in spec.cpp are ignored by mietc, so keep them equal
or drop them.

## Expected verdicts

For each file in `solutions/` (C, C++, Python, Java or Rust), the expected verdict is
the first of these that applies:

1. Its entry in the `solutions` list of config.json (path relative to `solutions/`).
2. Its folder: `ac/`, `wa/`, `tle/`, `rte/` or `incorrect/`.
3. The first verdict word in its file name, split on `_` and `-`:
   `wa_greedy.cpp`, `tle-quadratic.cpp`, `alt-solution_vector_wa-gpt.cpp`.
4. None: graded, shown with `?`, never a mismatch.

| Expected (config.json) | Satisfied by |
|---|---|
| `ACCEPTED` | AC |
| `WRONG_ANSWER` | WA |
| `TIME_LIMIT_EXCEEDED` | TLE |
| `RUNTIME_ERROR` | RTE or MLE |
| `INCORRECT_SOLUTION` | WA, RTE or MLE |
| `DO_NOT_RUN` | not run, shown as skipped |

A compile error satisfies nothing. `mietc sync` writes rules 2 and 3 into config.json.
The model solution (`solution.cpp`, `.c`, `.py`, `.java` or `.rs`, in that order) must get AC.

## Samples

`samples/sample_1.in`, `sample_1.out`, ... up to `sample_cases`. `mietc gen` runs
the model solution on each sample input and stops if its output doesn't match
(judged by the scorer when there is one). Keep the spec's `SampleTestCaseX()` the
same text.

## Scorer (optional)

`scorer.cpp`, for problems with more than one correct output (also set
`CustomScorer()` in the spec's `StyleConfig()`). Called as
`scorer <input> <expected output> <contestant output>`; the first line it prints
on stdout is the verdict, `AC` or `WA`. Anything else, or a crash, stops mietc
with an error naming the test. No partial points: DOMjudge judges right or wrong.
Without a scorer, outputs are compared token by token, ignoring whitespace.

## Communicator (interactive problems)

`communicator.cpp` and `"interactive": true` in config.json. Called with the input
file as `argv[1]`; it talks to the solution through stdin/stdout (flush after
every write) and writes `AC` or `WA` as the first line of stderr. When it exits,
a solution still running is stopped and the communicator's verdict stands.

## verifier.py

Reads one input on stdin; exits quietly when the input is valid and fails
(e.g. on `assert`) when it isn't. `mietc verify` runs it on every sample and test.
It is an independent check of the generator, so write it from the statement, not
from spec.cpp. It runs under CPython (`python.command` if set).

## What mietc writes

`tc/` (generated data, named `<slug>_<group>_<case>.in/.out`, samples
`<slug>_sample_<i>`) and `.mietc/` (builds, outputs). Never edit either by hand.
