---
title: "Problem package"
sidebar:
  order: 1
---

A problem package is the folder that holds one problem: its spec, its solutions, and the files mietc needs to grade them. In mietc it is simply the [problem folder](/guides/problem-folder/) that `mietc init` creates.

## Slug

The slug is the problem's codename, taken from the folder's name. If the folder is `my-contest/tree/`, the slug is `tree`, and every test case file starts with it: `tree_1.in`, `tree_1.out`. A slug may use the letters `a`-`z` and `A`-`Z`, digits and `-`.

Anything before an underscore is left out, so you can number folders without changing the slug. For the third problem of a contest, `my-contest/c_tree/` still gives the slug `tree`.

## What goes in it

- The [spec file](/generator/topic-guides/spec/), `spec.cpp`: the problem's formal description and its test cases.
- The model solution, `solution.cpp` (`.c`, `.py`, `.java` or `.rs`), and other solutions in `solutions/`.
- Optional [helpers](/generator/topic-guides/styles/): a custom scorer or a communicator.

[Problem folder](/guides/problem-folder/) lists every file mietc reads.
