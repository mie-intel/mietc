---
title: Problem folder
description: The files mietc expects in a problem folder.
sidebar:
  order: 1
---

mietc works on one problem folder at a time. This is the default layout, and
`mietc init` creates it for you:

```text
<slug>/
  config.json       limits, sample count, expected verdicts
  spec.cpp          the generator
  solution.cpp      model solution (.cpp, .c or .py)
  scorer.cpp        optional output checker
  communicator.cpp  interactive problems only
  verifier.py       input checker
  samples/          sample_1.in, sample_1.out, ...
  solutions/        other solutions
```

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

mietc reads `time_limit_ms`, `memory_limit_mb`, `sample_cases`, `solutions`
and `interactive`. Other keys are left alone, so you can keep whatever your
upload tooling needs in the same file. The `solutions` list is optional; see
[Expected verdicts](/guides/grading/#expected-verdicts).

## The other files

- **`spec.cpp`** declares the input format, the constraints and the test
  cases. See [Writing a generator](/generator/).
- **`solution.cpp`** produces the expected outputs. Its output on
  `samples/sample_i.in` must match `samples/sample_i.out`; `mietc gen` checks
  this.
- **`scorer.cpp`** is optional. It is called as
  `scorer <input> <expected output> <contestant output>` and prints `AC` or
  `WA`. Without it, mietc compares whitespace-separated tokens.
- **`communicator.cpp`** replaces the scorer for interactive problems
  (`"interactive": true`). It gets the input file as its first argument, talks
  to the solution over stdin/stdout, and prints `AC` or `WA` to stderr.
- **`verifier.py`** reads one input from stdin. It must exit quietly if the
  input is valid and crash (for example with a failed `assert`) if it isn't.

## What mietc writes

Only two places: `tc/`, the generated test data, and `.mietc/`, which holds
builds and outputs and carries its own `.gitignore`. `mietc init` and
`mietc sync` are the only commands that change files you commit.
