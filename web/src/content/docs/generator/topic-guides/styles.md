---
title: "Problem styles"
sidebar:
  order: 10
---

`StyleConfig()` in the problem spec says how the problem is judged: by comparing output, with a custom scorer, or interactively.

```cpp
void StyleConfig() {
    // options
}
```

The options:

## `NoOutput()`

If called, indicates that the problem does not need the test case output files. No `.out` files will be generated.

## `CustomScorer()`

If called, indicates that the solution's output will be checked with a custom [scorer](/generator/api/helpers/#scorer) (a.k.a. "checker") program.

Usually, the scorer does not need any test case output, so in most cases the `NoOutput()` option is also called.

For example, a typical problem which has multiple possible outputs, which is to be checked by a custom scorer program, can be configured as follows:

```cpp
void StyleConfig() {
    CustomScorer();
    NoOutput();
}
```

:::note
Put the scorer in `scorer.cpp`; mietc compiles it and uses it everywhere. During `mietc gen` it checks your sample outputs (unless `NoOutput()` is set), and during [grading](/guides/grading/) it judges every solution.
:::

## `InteractiveEvaluator()`

If called, indicates that the solution will communicate with a [communicator](/generator/api/helpers/#communicator) (a.k.a "interactor") program.

This option always requires the `NoOutput()` option to be called.

For example, a typical interactive problem can be configured as follows:

```cpp
void StyleConfig() {
    InteractiveEvaluator();
    NoOutput();
}
```

:::note
Put the communicator in `communicator.cpp` and set `"interactive": true` in `config.json`. mietc doesn't need it to generate test cases, only to [grade](/guides/grading/) solutions.
:::
