---
title: Templates
description: Start a problem from a complete, working example.
sidebar:
  order: 6
---

`mietc init` normally creates an empty problem folder. With `-t` it starts from a complete problem instead: generator, model solution, scorer or communicator, verifier, samples, and solutions that get each kind of verdict. All of it passes `gen`, `verify` and `grade-alt` straight away, so you can see a working problem before you turn it into your own.

```bash
mietc init my-problem -t best-pair
cd my-problem
mietc gen && mietc grade-alt
```

The template is downloaded from the [template folder](https://github.com/mie-intel/mietc/tree/master/template) of the mietc repository, so this needs internet. Without `-t`, `mietc init` works offline. To see what's available:

```bash
mietc init --list
```

## The templates

| Template | Problem | Its solutions show |
|---|---|---|
| `aplusb` | A + B, with values up to 2·10⁹ | AC in Python, and WA from a 32-bit sum that overflows |
| `best-pair` | The largest product of two elements, from [Tutorial 1](/generator/tutorials/tutorial-1/) | AC by sorting, WA from ignoring negatives, WA from overflow, TLE from trying every pair |
| `mst` | The weight of a minimum spanning tree, close to [Tutorial 2](/generator/tutorials/tutorial-2/) | AC with Prim, WA without a cycle check, TLE from a slow cycle check |
| `interactive` | Guess a hidden number in 30 questions | AC by binary search, WA from too many questions, RTE from a crash |

Each wrong solution starts with a comment saying what's wrong with it, and the spec has the test cases that catch it.

## Versions

A template can need a newer mietc than yours. mietc then stops before writing anything:

```text
mietc: template 'mst' needs mietc 0.3.0 or newer (you have 0.2.0)
       update: https://github.com/mie-intel/mietc/releases
```

`mietc update` gets you the latest version.

## Using another source

`MIETC_TEMPLATE_URL` points mietc at another copy of the template folder: a local path, such as a clone of the repository, or an https URL.

```bash
MIETC_TEMPLATE_URL=~/src/mietc/template mietc init p -t mst
```

## Adding a template

[template/README.md](https://github.com/mie-intel/mietc/blob/master/template/README.md) has the steps. In short: add a working problem folder and an entry in index.json, run `python3 template/build_index.py`, and run the templates test, which checks the index and grades every template.
