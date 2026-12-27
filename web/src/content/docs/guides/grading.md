---
title: Grading
description: How mietc decides what verdict a solution gets and what it should get.
sidebar:
  order: 3
---

## Expected verdicts

For each file in `solutions/` (C++, C, Python, Java or Rust), mietc takes the expected verdict from the first of these that applies:

1. An entry for that file in the solutions list of config.json, with its path relative to `solutions/`.
2. The folder it's in: `ac/`, `wa/`, `tle/`, `rte/` or `incorrect/`.
3. The first verdict word in its name, splitting on underscores and dashes. So wa_greedy.cpp, tle-quadratic.cpp and alt-solution_vector_wa-gpt.cpp all work.
4. Nothing: the file is still graded, shown with a "?" as its expected verdict, and never counts as a mismatch.

`mietc sync` writes what it found through rules 2 and 3 into config.json.

| Expected | Satisfied by |
|---|---|
| ACCEPTED | AC |
| WRONG_ANSWER | WA |
| TIME_LIMIT_EXCEEDED | TLE |
| RUNTIME_ERROR | RTE or MLE |
| INCORRECT_SOLUTION | WA, RTE or MLE |
| DO_NOT_RUN | not run, shown as skipped |

A compile error satisfies nothing.

## How a run is judged

The time limit is CPU time, taken from config.json and multiplied by `python.time_multiplier` for Python solutions, `java.time_multiplier` for Java solutions and `rust.time_multiplier` for Rust solutions. A wall-clock limit of twice the time limit plus one second catches programs that sleep or wait for input.

A program whose peak memory goes over the memory limit gets MLE. On macOS the limit isn't enforced while the program runs (macOS ignores it), but the verdict still uses the peak, so MLE is reported all the same. Output over 256 MB counts as WA, so a runaway print loop can't fill your disk.

C and C++ solutions get a stack as large as the memory limit, as on the judge, so deep recursion works. On Linux mietc raises the stack limit. Windows (where MinGW gives 1 MB) and macOS (where the limit stops at 64 MB) need the stack size built into the program, so mietc adds it when compiling, up to 512 MB on macOS.

Each language runs the way DOMjudge's default language settings run it. Python solutions run under PyPy (`pypy3`) when it's installed; without it mietc falls back to CPython and warns once, since CPython is often several times slower than the judge. A Python file that doesn't compile (a syntax error, or `return` outside a function) gets CE, as on DOMjudge.

Rust solutions are standalone `.rs` files with a `fn main()` entry point. mietc runs `rustc --edition=2021 -O` and grades the resulting executable directly. Use the standard library for dependencies. On Windows and macOS the executable uses the Rust toolchain's default stack size.

Java solutions are compiled with `javac -encoding UTF-8`, and the entry point is the class with `public static void main(String[] args)`, whatever the file is called. The JVM gets the memory limit minus 128 MB as heap (`-Xms` and `-Xmx`), a 64 MB stack (`-Xss64m`) and the serial garbage collector, as DOMjudge sets it, so a problem needs more than 128 MB of memory for Java. The memory used is the whole JVM's, so expect about 40 MB even for a tiny program.

The output is judged by the scorer, or token by token when there is none. The same scorer checks the samples during `mietc gen`. In an interactive problem the communicator decides: once it exits, a solution that is still running is stopped and the communicator's verdict stands.

A solution stops at its first failing test unless you pass `--full`.

## Timing

Timings get noisier as more solutions run at once. The default is half your
CPU cores, at most 4. Use `--jobs 1` when you need exact numbers, for example
when choosing a time limit.
