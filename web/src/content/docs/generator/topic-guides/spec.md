---
title: "Spec file"
sidebar:
  order: 2
---

Most of the work of preparing test data is writing the spec file. Together with the model solution (and a scorer or communicator, if the problem has one), it defines every test case of the problem.

To write a spec file, create a C++ source file called `spec.cpp` in the problem package directory, and include the following header:

```cpp
#include <tcframe/spec.hpp>
```

Everything lives in the `tcframe` namespace, so import it:

```cpp
using namespace tcframe;
```

In this file, you will be writing two classes: `ProblemSpec` and `TestSpec`.

## Problem spec

A **problem spec** is a formal representation of a problem statement/description. It is the first step and the source of truth of the entire preparation of a problem. Once a problem spec is finalized, the corresponding test spec and a reference solution can then be developed.

The problem spec is a class called `ProblemSpec` that inherits `BaseProblemSpec`.

```cpp
class ProblemSpec : public BaseProblemSpec {
protected:
    ...
};
```

All members of this class must go into the **protected** section, except for private helper methods.

- [I/O variables](/generator/topic-guides/io-variables/): member variables which compose the I/O formats.
- [I/O formats](/generator/topic-guides/io-formats/): how I/O variables are arranged in actual test case files.
- [Constraints](/generator/topic-guides/constraints/): conditions that I/O variables must satisfy.
- [Subtasks](/generator/topic-guides/subtasks/): set of constraints in subproblems.


## Test spec

A **test spec** defines the actual test cases for a particular problem spec. For problems with subtasks, it also defines how the test cases are distributed to the subtasks.

The test spec is a class called `TestSpec` that inherits `BaseTestSpec<ProblemSpec>`.

```cpp
class TestSpec : public BaseTestSpec<ProblemSpec> {
protected:
    ...
};
```

All members of this class must go in the **protected** section, except for private helper methods.

- [Test cases](/generator/topic-guides/test-cases/): particular set of values of input variables.
- [Test groups](/generator/topic-guides/test-groups/): set of test cases which conform to the same set of subtasks.

## Building and running it

`mietc gen` compiles `spec.cpp` together with the tcframe headers built into mietc, using the `cpp.spec.flags` from your [`mietc.yaml`](/guides/configuration/) (C++20 with `-O2` by default). The result is a small program called the runner, kept in `.mietc/build/runner`. mietc then runs it to write `tc/`, with your model solution producing the outputs.

You never need to build or start the runner yourself. If you want to know what it accepts, the [runner reference](/generator/api/runner/) lists its options.
