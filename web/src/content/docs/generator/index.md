---
title: "Writing a generator"
description: "Write a test case generator: input format, constraints and test cases."
---

A generator is a C++ file, `spec.cpp`, that describes a problem's input and output and lists its test cases. `mietc gen` compiles it, writes every test case into `tc/`, and refuses any case that breaks the constraints you wrote down.

The API is [tcframe](https://github.com/ia-toki/tcframe)'s. mietc started as a fork of it, so a spec written for tcframe works here unchanged, and these pages started as tcframe's documentation.

Here is the whole idea on A+B:

1. Specify input/output variables.
    ```cpp
    int A, B;
    int sum;
    ```

1. Specify input/output formats, using a rich set of format macros.
    ```cpp
    void InputFormat() {
        LINE(A, B); // A line containing space-separated A and B
    }
    void OutputFormat() {
        LINE(sum);
    }
    ```

1. Specify the grading configuration.
    ```cpp
    void GradingConfig() {
        TimeLimit(2);
        MemoryLimit(64);
    }
    ```

1. Specify the constraints. Subtasks are supported.
    ```cpp
    void Constraints() {
        CONS(1 <= A && A <= 1000);
        CONS(1 <= B && B <= 1000);
    }
    ```

1. Specify the sample test cases.
    ```cpp
    void SampleTestCase1() {
        Input({
            "2 8"
        });
        Output({
            "10"
        });
    }
    void SampleTestCase2() {
        Input({
            "42 100"
        });
        Output({
            "142"
        });
    }
    ```

1. Specify the official test cases. Simple random number generator is available.
    ```cpp
    void TestCases() {
        CASE(A = 1, B = 1);
        CASE(A = 77, B = 99);
        CASE(A = rnd.nextInt(1, 1000), B = rnd.nextInt(1, 1000));
    }
    ```

1. Write the model solution in `solution.cpp` (C, C++, Python, Java and Rust work too). mietc compiles it and runs it on every input to get the expected outputs.
    ```cpp
    #include <iostream>
    using namespace std;

    int main() {
        int A, B;
        cin >> A >> B;
        cout << (A + B) << endl;
    }
    ```

1. Run `mietc gen`. The `.in` and `.out` files appear in `tc/`.

1. Write an invalid case, such as `CASE(A = 0, B = 1)`, and generation stops with the case and the constraint it breaks:
    ```text
    aplusb_4  FAILED
      A = 0, B = 1
      * Does not satisfy constraints, on:
        - 1 <= A && A <= 1000
    mietc: generation failed (1 of 4 test cases)
    ```


## What it covers

- Batch and interactive problems.
- ICPC-style problems, and IOI-style problems with subtasks and points.
- Several test cases in one file, with a count on the first line.
- A small random number generator, seeded so every run gives the same data.

Grading lives in mietc itself: [`mietc grade-alt`](/guides/grading/) runs every solution under the time and memory limits on Linux, macOS and Windows. For compilers and setup, see [Getting started](/getting-started/).

## Why a generator

Hand-written test files are slow to make and easy to get wrong. A generator is one small file you can review and keep in git instead of a 20 MB zip, and when a constraint changes mid-development you edit one line and run `mietc gen` again.

A framework on top of that saves the boring parts: naming files (`foo_1.in`, `foo_1.out`), running the model solution on every input, checking each case against the constraints. It also gives every problem in a contest the same shape, which makes it easier for setters to review each other's work.

## Credits

tcframe was written by Ashar Fuadi and described in a paper at the IOI conference in 2015: [Introducing tcframe: A Simple and Robust Test Cases Generation Framework](http://ioinformatics.org/oi/files/volume9.pdf#page=59). It was inspired by [testlib](https://github.com/MikeMirzayanov/testlib) by Mike Mirzayanov and others. Both tcframe and mietc are MIT-licensed; tcframe's source is at [ia-toki/tcframe](https://github.com/ia-toki/tcframe).
