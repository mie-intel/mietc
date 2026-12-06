---
title: "Helper programs"
sidebar:
  order: 6
---

A problem can bring two kinds of helper programs: a scorer (`scorer.cpp`) that judges an output, and a communicator (`communicator.cpp`) that talks to the solution in an interactive problem. mietc compiles them with the `cpp.scorer.flags` from [`mietc.yaml`](/guides/configuration/) and runs them in both `mietc gen` and grading. Without a scorer, mietc compares whitespace-separated tokens.

## Scorer

A scorer reads the contestant's output and then outputs the verdict.

|Input||
|-|-|
|argv[1]|test case input filename|
|argv[2]|test case output filename|
|argv[3]|contestant's output filename|

|Output||
|-|-|
|stdout|verdict (see the [format](#verdict-format) in the next section)|

Here is an example scorer which gives AC if the contestant's output differs not more than 1e-9 from the official output.

```cpp title="scorer.cpp"
#include <bits/stdc++.h>
using namespace std;

int wa() {
    cout << "WA" << endl;
    return 0;
}

int ac() {
    cout << "AC" << endl;
    return 0;
}

int main(int argc, char* argv[]) {
    ifstream tc_in(argv[1]);
    ifstream tc_out(argv[2]);
    ifstream con_out(argv[3]);

    double tc_ans;
    tc_out >> tc_ans;

    double con_ans;
    if (!(con_out >> con_ans)) {
        return wa();
    }

    if (abs(tc_ans - con_ans) < 1e-9) {
        return ac();
    } else {
        return wa();
    }
}
```

---

## Communicator

A communicator communicates with the contestant's solution program via stdin/stdout, and then outputs the verdict to stderr.

|Input||
|-|-|
|argv[1]|test case input filename|
|stdin|input from contestant's program|

|Output||
|-|-|
|stdout|output to contestant's program|
|stderr|verdict (see the [format](#verdict-format) in the next section)|

Make sure the communicator flushes after every time it writes output.

Here is an example communicator program in a typical binary search problem.

```cpp title="communicator.cpp"
#include <bits/stdc++.h>
using namespace std;

int ac() {
    cerr << "AC" << endl;
    return 0;
}

int wa() {
    cerr << "WA" << endl;
    return 0;
}

int main(int argc, char* argv[]) {
    ifstream tc_in(argv[1]);

    int N;
    tc_in >> N;

    int guesses_count = 0;

    while (true) {
        int guess;
        cin >> guess;

        guesses_count++;

        if (guesses_count > 10) {
            return wa();
        } else if (guess < N) {
            cout << "TOO_SMALL" << endl;
        } else if (guess > N) {
            cout << "TOO_LARGE" << endl;
        } else {
            return ac();
        }
    }
}
```

---

## Verdict format

The first line a scorer prints (or, for a communicator, writes to stderr) is the verdict:

|Verdict|Meaning|
|-|-|
|`AC`|The output is correct.|
|`WA`|The output is wrong.|

Anything else, or a helper that crashes, stops mietc with an error that names the test case. Plain tcframe also accepts partial points (`OK` followed by a score); mietc doesn't, because DOMjudge judges a test case as right or wrong.
