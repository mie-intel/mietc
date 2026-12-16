---
title: Commands
description: Every mietc command and what it does.
sidebar:
  order: 2
---

Each command works on the current folder, or on the problem folder you give as its last argument. `compile` and `grade` take it as `--path <folder>` instead, because their first argument is something else.

| Command | What it does |
|---|---|
| `mietc init <slug>` | Create an empty problem folder, and a mietc.yaml if there's none above it. |
| `mietc init <slug> -t <name>` | Create the folder from a complete [template](/guides/templates/). Needs internet. |
| `mietc init --list` | List the templates. |
| `mietc compile [target]` | Compile everything, or just the spec, the model solution, the scorer, the communicator or the other solutions. Builds are cached. |
| `mietc gen` | Build the generator, write the test data, and check the samples against the model solution. Does nothing if nothing changed. |
| `mietc verify` | Run the verifier on every sample and every generated input. |
| `mietc grade [file]` | Grade one solution (the model if you name none) and show each test's verdict, time and memory. |
| `mietc grade-alt` | Grade the model and every other solution, and print one table. Exits with status 1 if any verdict is not the expected one. |
| `mietc sync` | Add new solution files to config.json, and report conflicts and missing files. |
| `mietc check` | Run the [portability check](/guides/portability/) on every source file. |
| `mietc config` | Show the settings in effect, the mietc.yaml files they came from, and the tools and their versions. |
| `mietc config --init` | Write a default mietc.yaml, with comments, into the current folder. |
| `mietc update [version]` | Install the latest release, or the version you name. See [Updates](/updates/). |
| `mietc update --check` | Show the installed and the latest version. |
| `mietc skill install` | Install the skill that teaches AI agents to use mietc. See [Working with AI agents](/guides/ai-agents/). |
| `mietc skill print` | Print the skill, to paste into an agent. |

## Options

| Option | What it does |
|---|---|
| `--color auto\|always\|never` | When to use colors. `NO_COLOR` is respected too. |
| `--jobs N` | How many solutions are graded at once. |
| `grade-alt --full` | Run every test of every solution instead of stopping at the first failure, and list each test after the table. |

## Reading grade-alt

```text
solution          expected  got           max time  max mem  status
solution.cpp      AC        AC            0.09s     22MB     ok
ac/naive.cpp      AC        AC            0.36s     100MB    ok
alt_sol-wa.cpp    WA        WA on tc_1_2  0.04s     9MB      ok
tle/overflow.cpp  TLE       WA on tc_1_7  0.12s     12MB     MISMATCH
time limit 1.0s · slowest AC 0.36s (2.8x headroom)
```

The "expected" column comes from the solution's folder (ac/naive.cpp is expected to pass) or, for a file outside the verdict folders, from a verdict word in its name: alt_sol-wa.cpp is expected to get WA. [Expected verdicts](/guides/grading/#expected-verdicts) has the full rules, including config.json.

The "got" column shows the first test a solution failed. Max time is CPU time, the largest over the tests that ran. The last line compares the slowest accepted solution with the time limit, and mietc warns you when an accepted solution uses more than half of the limit or a TLE solution finishes close to it. In a terminal, AC is green, WA red and everything else yellow.

For editor autocomplete in spec.cpp, run `mietc config` and add the header folder it prints to your editor's include path.
