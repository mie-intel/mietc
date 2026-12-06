---
title: Getting started
description: Install mietc and prepare your first problem.
---

## Install

On Debian or Ubuntu, download `mietc_<version>_amd64.deb` from the
[latest release](https://github.com/mie-intel/mietc/releases) and run:

```bash
sudo apt install ./mietc_<version>_amd64.deb
```

On Windows, download `mietc-x86_64-pc-windows-msvc.zip` from the same page and
put `mietc.exe` somewhere on your `PATH`.

mietc doesn't install compilers. Install the ones your problems use: `g++` for
C++ (on Windows, MinGW-w64; [w64devkit](https://github.com/skeeto/w64devkit)
works), `gcc` for C, and Python for `verifier.py` and Python solutions.
Generators are C++, so you need `g++` in any case.

From 0.2.0 on, `mietc update` installs new releases for you. See
[Updates](/updates/) for what changed in each version.

You don't set any environment variable. The generator headers are built into
the `mietc` binary.

## Your first problem

```bash
mietc init my-problem
cd my-problem
```

This creates a [problem folder](/guides/problem-folder/). Write the generator
in `spec.cpp` (see [Writing a generator](/generator/)), the model solution in
`solution.cpp`, and the input checker in `verifier.py`. Put other solutions in
`solutions/ac/`, `solutions/wa/`, `solutions/tle/` or `solutions/rte/`,
depending on the verdict they should get.

To start from a complete, working problem instead, use a
[template](/guides/templates/): `mietc init my-problem -t best-pair`.

Then:

```bash
mietc gen        # build the generator, write tc/, check the samples
mietc verify     # run verifier.py on every input
mietc grade-alt  # grade every solution against its expected verdict
```

`grade-alt` prints one row per solution and exits with status 1 if any of
them gets a verdict it shouldn't. See [Commands](/guides/commands/) for the
rest.

## Sharing settings

Compiler flags and other settings live in `mietc.yaml`. Create one next to
your problem folders so they all use it:

```bash
mietc config --init
```

See [Configuration](/guides/configuration/).
