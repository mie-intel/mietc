---
title: Portability check
description: How mietc catches code that compiles on one machine but not on the judge.
sidebar:
  order: 4
---

Setters don't all use the same OS, and the judge runs Linux. Before compiling anything, mietc scans each source file for code that would break somewhere else. It does this on every OS, so a setter on Windows sees the Linux failure on their own machine.

Errors stop the file from compiling; it shows up as CE (portability):

| Problem | Examples |
|---|---|
| Include names in the wrong case (Linux cares, Windows doesn't) | `<Vector>`, `<Bits/stdc++.h>` |
| Windows-only headers and functions | `windows.h`, `conio.h`, `_getch`, `__int64`, `scanf_s`, `#pragma comment` |
| Linux-only headers MinGW doesn't have, in the spec, scorer or communicator (every setter compiles those) | `sys/resource.h`, `termios.h` |
| Windows-only Python modules | `msvcrt`, `winreg`, `winsound` |

Warnings are shown but don't stop anything:

| Problem | Examples |
|---|---|
| A plain `long`: 32 bits on Windows, 64 bits on Linux and macOS | `long x;` |
| Windows habits | `%I64d`, `system("pause")`, `fflush(stdin)` |

Comments and string literals are ignored. To silence one line, end it with `// mietc: allow`. To hide all warnings, set `check.warnings: false` in [mietc.yaml](/guides/configuration/).

`mietc check` lists every finding with its file and line. `grade` and `grade-alt` run the same check before they compile anything.
