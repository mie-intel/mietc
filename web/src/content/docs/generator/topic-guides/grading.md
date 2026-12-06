---
title: "Grading"
sidebar:
  order: 11
---

Grading runs your solutions on the generated test cases and checks each one gets the verdict you expect. In mietc you do it with two commands:

```bash
mietc grade solutions/wa/off-by-one.cpp   # one solution, every test case listed
mietc grade-alt                           # the model and everything in solutions/
```

[Grading](/guides/grading/) in the Guides section explains the output, how the expected verdict of each solution is worked out, and how a run is judged. This page covers the parts that live in the spec.

## Time and memory limits

mietc takes the limits from `config.json`, the same file DOMjudge reads:

```json
{
  "time_limit_ms": 1000,
  "memory_limit_mb": 256
}
```

A spec can also declare limits in `GradingConfig()`:

```cpp
void GradingConfig() {
    TimeLimit(1);      // seconds
    MemoryLimit(256);  // MB
}
```

mietc ignores these; only plain tcframe uses them. If you keep `GradingConfig()`, keep it equal to `config.json` so the two never disagree.

## Scorer and communicator

If the problem uses a [custom scorer or a communicator](/generator/topic-guides/styles/), put it in `scorer.cpp` or `communicator.cpp`. mietc compiles it and passes it to every grading run, so there is nothing to build or pass by hand. The [helper programs](/generator/api/helpers/) reference describes what they read and print.

## Subtasks

`Points()` in each `SubtaskX()` matters for IOI-style judges. mietc grades for DOMjudge, where a test case is either right or wrong, so it reports one verdict per solution, the first test case it failed on, and doesn't add up subtask points.

To check that a solution solves some subtasks and not others, put it in the folder of the verdict it should get (`solutions/wa/` for a solution that fails a later subtask), and `grade-alt` will tell you if that changes.
