---
title: Portability check
description: How mietc catches code that compiles on one machine but not on the judge.
sidebar:
  order: 4
---

Setters don't all use the same OS, and the judge runs Linux. Before compiling
anything, mietc scans the source for code that would break somewhere else. It
does this on every OS, so someone on Windows sees the Linux failure locally.

These are errors. The solution shows up as `CE (portability)`:

- include names with the wrong letter case, like `<Vector>` or
  `<Bits/stdc++.h>` (Windows doesn't care, Linux does)
- Windows-only headers and functions: `windows.h`, `conio.h`, `_getch`,
  `__int64`, `scanf_s`, `#pragma comment`
- Linux-only headers that MinGW doesn't ship, such as `sys/resource.h` and
  `termios.h`, but only in `spec.cpp`, `scorer.cpp` and `communicator.cpp`,
  since every setter has to compile those
- Windows-only Python modules: `msvcrt`, `winreg`, `winsound`

These are warnings:

- a plain `long`, which is 32 bits on Windows and 64 bits on Linux and macOS
- `%I64d`, `system("pause")` and `fflush(stdin)`

Comments and string literals are ignored. To silence one line, end it with
`// mietc: allow`. To hide all warnings, set `check.warnings: false` in
[`mietc.yaml`](/guides/configuration/).

Run `mietc check` to see every finding with its file and line. `grade` and
`grade-alt` run the same check before compiling.
