---
title: Grading
description: How mietc decides what verdict a solution gets and what it should get.
sidebar:
  order: 3
---

## Expected verdicts

For each file in `solutions/` (C++, C or Python), mietc uses the first rule
that matches:

1. An entry in `config.json`'s `solutions` list with the same `filename`,
   relative to `solutions/`.
2. The folder the file is in: `solutions/ac/`, `wa/`, `tle/`, `rte/` or
   `incorrect/`.
3. The first verdict word in the file name, splitting on `_` and `-`:
   `ac`, `wa`, `tle`, `rte` or `inc`. So `wa_greedy.cpp`, `tle-quadratic.cpp`
   and `alt-solution_vector_wa-gpt.cpp` all work.
4. Nothing matched: the file is still graded, shown with expected `?`, and
   never counts as a mismatch.

`mietc sync` writes the verdicts found through rules 2 and 3 into
`config.json`.

| Expected | Satisfied by |
|---|---|
| `ACCEPTED` | AC |
| `WRONG_ANSWER` | WA |
| `TIME_LIMIT_EXCEEDED` | TLE |
| `RUNTIME_ERROR` | RTE or MLE |
| `INCORRECT_SOLUTION` | WA, RTE or MLE |
| `DO_NOT_RUN` | not run, shown as `skipped` |

A compile error satisfies nothing.

## How a run is judged

- The CPU time limit is `time_limit_ms`, multiplied by
  `python.time_multiplier` for Python. A wall-clock limit of twice the time
  limit plus one second catches programs that sleep or wait.
- A program whose peak memory goes over `memory_limit_mb` gets MLE.
- Output over 256 MB counts as WA, so a runaway print loop can't fill your
  disk.
- Solutions get a stack as large as the memory limit, like on the judge, so
  deep recursion works. On Linux mietc raises the stack limit; on Windows
  (MinGW's default is 1 MB) and macOS (the limit can't go past 64 MB) the stack
  size is linked into the solution, on macOS up to 512 MB.
- On macOS the memory limit is not enforced while a program runs (macOS
  ignores it); the verdict uses the program's peak memory, so MLE is still
  reported.
- The output is judged by `scorer.cpp`, or by comparing whitespace-separated
  tokens when there is no scorer. The same scorer checks the samples during
  `mietc gen`.
- For interactive problems the communicator decides. Once it has exited, a
  solution that is still running is stopped and the communicator's verdict
  stands.
- A solution stops at its first failing test unless you pass `--full`.

## Timing

Timings get noisier as more solutions run at once. The default is half your
CPU cores, at most 4. Use `--jobs 1` when you need exact numbers, for example
when choosing a time limit.
