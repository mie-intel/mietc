---
title: Configuration
description: Compiler flags and other settings in mietc.yaml.
sidebar:
  order: 5
---

`mietc.yaml` is optional. mietc reads the nearest one above the problem
folder, then `<problem>/mietc.yaml`, then command-line flags. Each key
overrides the one before, so a problem's own file only needs the keys it
changes. Unknown keys are an error, to catch typos.

Create the shared file next to your problem folders:

```bash
mietc config --init
```

It writes this, which you can then edit:

```yaml
# mietc settings for every problem folder below this directory.
# A problem folder can have its own mietc.yaml to override any key here.

cpp:
  # compiler: g++      # default: g++ (macOS: Homebrew's newest g++-NN)
  # solution.cpp and solutions/**: match your DOMjudge C++ language settings.
  solution:
    flags: [-std=gnu++20, -O2, -Wall, -pipe]
  # scorer.cpp and communicator.cpp.
  scorer:
    flags: [-std=c++23, -O1, -Wall, -pedantic]
  # spec.cpp (the tcframe generator); does not need to match the judge.
  spec:
    flags: [-std=c++20, -O2]

c:
  # compiler: gcc      # default: gcc (macOS: Homebrew's newest gcc-NN)
  solution:
    flags: [-std=gnu11, -O2, -Wall, -pipe, -lm]

python:
  # command: python3   # default: python3 (Windows: py)
  time_multiplier: 1     # Python solutions get time_limit_ms x this

grade:
  # jobs: 4              # solutions graded in parallel (default: half the CPUs, at most 4);
                         # more jobs = noisier timings

check:
  warnings: true         # show portability warnings (e.g. plain `long`)
```

A per-problem override, for a problem whose judge gives Python twice the time:

```yaml
python:
  time_multiplier: 2
```

## Keys

| Key | Default | Used for |
|---|---|---|
| `cpp.compiler` | `g++` (macOS: Homebrew's newest `g++-NN`) | C++ compiler, a name on `PATH` or a full path |
| `cpp.solution.flags` | `[-std=gnu++20, -O2, -Wall, -pipe]` | `solution.cpp` and `solutions/`; match your judge |
| `cpp.scorer.flags` | `[-std=c++23, -O1, -Wall, -pedantic]` | `scorer.cpp`, `communicator.cpp` |
| `cpp.spec.flags` | `[-std=c++20, -O2]` | `spec.cpp` |
| `c.compiler` | `gcc` (macOS: Homebrew's newest `gcc-NN`) | C compiler |
| `c.solution.flags` | `[-std=gnu11, -O2, -Wall, -pipe, -lm]` | C solutions |
| `python.command` | `python3` (Windows: `py`) | Python interpreter |
| `python.time_multiplier` | `1` | time limit factor for Python solutions |
| `grade.jobs` | half the CPU cores, at most 4 | solutions graded at once |
| `check.warnings` | `true` | show portability warnings |

Run `mietc config` in a problem folder to see the values in effect and which
files they came from.
