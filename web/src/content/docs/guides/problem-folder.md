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
  solution.cpp      model solution (.cpp, .c, .py, .java or .rs)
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

mietc reads five of these keys: the two limits, the number of samples, the expected verdicts and whether the problem is interactive. It leaves every other key alone, so the same file can hold whatever your upload tooling needs. The solutions list is optional; see [Expected verdicts](/guides/grading/#expected-verdicts).

## The other files

The generator, `spec.cpp`, declares the input format, the constraints and the test cases. [Writing a generator](/generator/) covers it.

The model solution produces the expected outputs. `mietc gen` also runs it on every sample input and stops if its answer differs from the sample output.

A scorer is optional. mietc calls it with three files (the input, the expected output and the contestant's output) and reads AC or WA from the first line it prints. Without one, mietc compares the outputs token by token, ignoring whitespace.

Interactive problems use a communicator instead, with `"interactive": true` in the config. It gets the input file as its first argument, talks to the solution over standard input and output, and writes AC or WA to standard error. Try the [interactive guessing game](/guides/interactive/). [Helper programs](/generator/api/helpers/) has examples of both.

The verifier, `verifier.py`, reads one input on standard input. It should exit quietly when the input is valid and fail, for example on an `assert`, when it isn't.

## What mietc writes

mietc writes to two places only: `tc/` for the generated test data, and `.mietc/` for builds and scratch output, which has its own `.gitignore`. The only commands that touch files you commit are `mietc init` and `mietc sync`.
