---
title: Templates
description: Start a problem from a complete, working example.
sidebar:
  order: 6
---

`mietc init` normally creates an empty problem folder. With `-t`, it starts
from a complete problem instead: generator, model solution, scorer or
communicator, verifier, samples, and solutions that get every kind of verdict.
Everything passes `gen`, `verify` and `grade-alt` right away, so you can see a
working problem before you change it into your own.

```bash
mietc init my-problem -t best-pair
cd my-problem
mietc gen && mietc grade-alt
```

`-t` downloads the template from the
[`template/` folder](https://github.com/mie-intel/mietc/tree/master/template)
of the mietc repository, so it needs internet. `mietc init my-problem`
without `-t` works offline.

To see what is available:

```bash
mietc init --list
```

## The templates

| Template | Problem | Solutions in `solutions/` |
|---|---|---|
| `aplusb` | A + B, with values up to 2·10⁹ | `ac/python.py`, `wa/int-overflow.cpp` |
| `best-pair` | Largest product of two elements (the [tutorial](/generator/tutorials/tutorial-1/) problem) | `ac/sort.cpp`, `wa/two-largest.cpp`, `wa/overflow.cpp`, `tle/naive.cpp` |
| `mst` | Weight of a minimum spanning tree | `ac/prim.cpp`, `wa/no-cycle-check.cpp`, `tle/naive-kruskal.cpp` |
| `interactive` | Guess a hidden number in 30 questions | `ac/binary-search.cpp`, `wa/too-many-queries.cpp`, `rte/crash.cpp` |

Each wrong solution has a comment at the top saying what is wrong with it, and
the test spec has the cases that catch it.

## Versions

A template can need a newer mietc than the one you have. mietc then stops
before writing anything:

```text
mietc: template 'mst' needs mietc 0.3.0 or newer (you have 0.2.0)
       update: https://github.com/mie-intel/mietc/releases
```

## Using another source

`MIETC_TEMPLATE_URL` points mietc at another copy of the `template/` folder: a
local path (for example a clone of the repository) or an `https://` URL.

```bash
MIETC_TEMPLATE_URL=~/src/mietc/template mietc init p -t mst
```

## Adding a template

See [`template/README.md`](https://github.com/mie-intel/mietc/blob/master/template/README.md).
In short: add a working problem folder, add it to `template/index.json`, run
`python3 template/build_index.py`, and run the `templates` test, which checks
the index and grades every template.
