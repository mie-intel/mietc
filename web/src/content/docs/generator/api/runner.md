---
title: "Runner program"
sidebar:
  order: 5
---

The runner is your `spec.cpp` compiled together with tcframe. `mietc gen` builds it into `.mietc/build/runner` and runs it from the problem folder like this:

```bash
.mietc/build/runner --solution="<model solution>" --scorer="<scorer>"
```

For an interactive problem, `--communicator` takes the place of `--scorer`. You don't run it yourself; this page is for when you want to know what it accepts.

## Generating test cases

| Option | What it does | Default |
|---|---|---|
| `--output=<dir>` | Folder the test cases are written to | `tc` |
| `--solution=<command>` | Command that produces the `.out` files | `./solution` |
| `--scorer=<command>` | Scorer that checks the sample outputs in the spec | `./scorer` |
| `--seed=<seed>` | Seed for `rnd` in the test spec | `0` |

mietc never passes a seed, so the same spec always gives the same test data.

## Grading with plain tcframe

`./runner grade` grades one solution with tcframe's own grader. mietc doesn't use it: [`mietc grade` and `mietc grade-alt`](/guides/grading/) take the limits from `config.json`, measure time and memory on every OS, and check expected verdicts. For completeness, the grader accepts `--solution`, `--scorer`, `--communicator` and `--output` as above, plus `--time-limit=<s>`, `--memory-limit=<mb>`, `--no-time-limit`, `--no-memory-limit` and `--brief`.
