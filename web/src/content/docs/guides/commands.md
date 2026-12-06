---
title: Commands
description: Every mietc command and what it does.
sidebar:
  order: 2
---

Commands work on the problem folder given as their last argument, or the
current folder. `compile` and `grade` take it as `--path <folder>` instead,
because their first argument is the target or the solution file.

| Command | What it does |
|---|---|
| `mietc init <slug>` | Create a new problem folder, plus a `mietc.yaml` if none is found above it. |
| `mietc init <slug> -t <name>` | Create the folder from a complete [template](/guides/templates/) instead. Needs internet. |
| `mietc init --list` | List the templates. |
| `mietc compile [target]` | Compile with the flags from `mietc.yaml`. `target` is `all` (default), `spec`, `solution`, `scorer`, `communicator` or `solutions`. Builds are cached. |
| `mietc gen` | Build the generator from `spec.cpp`, write `tc/`, and check `samples/` against the model solution. Skipped when nothing changed. |
| `mietc verify` | Run `verifier.py` on every sample and every input in `tc/`. |
| `mietc grade [file]` | Grade one solution (default: the model) on every test and show each test's verdict, time and memory. |
| `mietc grade-alt` | Grade the model and everything in `solutions/` and print one table. Exits with status 1 if any solution's verdict differs from the expected one. |
| `mietc sync` | Add files in `solutions/` to `config.json`, using their folder or name, and report conflicts and missing files. |
| `mietc check` | Run the [portability check](/guides/portability/) on every source. |
| `mietc config` | Show the settings in effect, which `mietc.yaml` files they came from, the tools and their versions, and where the generator headers are. |
| `mietc config --init` | Write a default, commented `mietc.yaml` into the current folder. |
| `mietc update [version]` | Install the latest release, or the given version. Checks the download against the release's `SHA256SUMS`. Uses `apt` when mietc came from the `.deb`. |
| `mietc update --check` | Show the installed and the latest version. |

## Options

- `--color auto|always|never` controls colors. `NO_COLOR` is honoured too.
- `--jobs N` sets how many solutions are graded at once.
- `grade-alt --full` runs every test of every solution instead of stopping at
  the first failure, and lists each test after the table.

## Reading `grade-alt`

```text
solution          expected  got           max time  max mem  status
solution.cpp      AC        AC            0.09s     22MB     ok
ac/naive.cpp      AC        AC            0.36s     100MB    ok
tle/overflow.cpp  TLE       WA on tc_1_7  0.12s     12MB     MISMATCH
time limit 1.0s · slowest AC 0.36s (2.8x headroom)
```

`got` shows the first failing test. `max time` is CPU time, the largest over
the tests that ran. The footer compares the slowest accepted solution with
the time limit, and mietc prints a warning when an accepted solution uses
more than half of the limit or a TLE solution finishes close to it. In a
terminal, AC is green, WA red and everything else yellow.

Editor autocomplete for `#include <tcframe/spec.hpp>`: run `mietc config` and
add the printed header folder to your editor's include path.
