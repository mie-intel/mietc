---
title: Interactive problems
description: Run a number guessing game with a tcframe communicator and binary search.
sidebar:
  order: 6
---

This adaptation of [OSN 2010 0D](https://tlx.toki.id/problems/osn-2010/0D) uses a range from 1 to 30 and allows ten guesses. The judge sends two bounds and keeps the target secret. Each guess gets one line back.

| Solution sends | Judge replies |
| --- | --- |
| | `1 10` |
| `5` | `terlalu besar` |
| `2` | `terlalu kecil` |
| `3` | `selamat` |

## Create the problem

Create a folder called `guess` and save the following five files inside it.

## config.json

Enable interactive grading. The two-second limit applies to the solution.

```json title="config.json"
{
  "code": "B",
  "title": "Guess",
  "memory_limit_mb": 64,
  "time_limit_ms": 2000,
  "sample_cases": 0,
  "solutions": [],
  "executable_name": "guess",
  "interactive": true
}
```

## spec.cpp

Each private input contains the lower bound, upper bound and target. The cases exercise both endpoints and a range with just one possible answer.

```cpp title="spec.cpp"
#include <tcframe/spec.hpp>

using namespace tcframe;

class ProblemSpec : public BaseProblemSpec {
protected:
    int A, B, N;

    void InputFormat() {
        LINE(A, B, N);
    }

    void StyleConfig() {
        InteractiveEvaluator();
    }

    void GradingConfig() {
        TimeLimit(2);
        MemoryLimit(64);
    }

    void Constraints() {
        CONS(1 <= A && A <= N && N <= B && B <= 30);
    }
};

class TestSpec : public BaseTestSpec<ProblemSpec> {
protected:
    void SampleTestCase1() {
        Input({
            "1 10 3"
        });
    }

    void TestCases() {
        CASE(A = 1, B = 30, N = 1);
        CASE(A = 7, B = 7, N = 7);
        CASE(A = 5, B = 30, N = 30);
    }
};
```

## verifier.py

Check that the target lies inside the interval.

```python title="verifier.py"
import sys

a, b, target = map(int, sys.stdin.read().split())
assert 1 <= a <= target <= b <= 30
```

## communicator.cpp

The communicator reads the private file from `argv[1]`. It sends messages on stdout and writes the verdict to stderr. Both programs flush each message with `endl` so the other side can read it immediately.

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

int main(int argc, char** argv) {
    ifstream tc_in(argv[1]);

    int low, high, target;
    tc_in >> low >> high >> target;
    cout << low << ' ' << high << endl;

    for (int turn = 0; turn < 10; ++turn) {
        int guess;
        if (!(cin >> guess)) return wa();
        if (guess == target) {
            cout << "selamat" << endl;
            return ac();
        }
        cout << (guess < target ? "terlalu kecil" : "terlalu besar") << endl;
    }
    return wa();
}
```

## solution.cpp

Binary search needs at most five guesses for 30 numbers. Read a whole line with `getline(cin >> ws, response)` because the hints contain spaces.

```cpp title="solution.cpp"
#include <bits/stdc++.h>
using namespace std;

int main() {
    int lo, hi;
    cin >> lo >> hi;
    while (lo <= hi) {
        int mid = (lo + hi) / 2;
        cout << mid << endl;

        string response;
        getline(cin >> ws, response);

        if (response == "terlalu kecil") {
            lo = mid+1;
        } else if (response == "terlalu besar") {
            hi = mid-1;
        } else {
            break;
        }
    }
}
```

## Run the judge

From inside `guess`, run these commands.

```sh
mietc gen
mietc verify
mietc grade-alt
```

The model should get AC. To test the ten-guess limit, save this program as
`solutions/wa/always_one.cpp` and run `mietc grade-alt` again.

```cpp title="solutions/wa/always_one.cpp"
#include <iostream>
#include <string>
int main() {
    int low, high;
    std::cin >> low >> high;
    for (int i = 0; i < 10; ++i) {
        std::cout << 1 << std::endl;
        std::string reply;
        if (!std::getline(std::cin >> std::ws, reply) || reply == "selamat") break;
    }
}
```

On the sample, the target is 3. After ten guesses of 1, the communicator returns WA.
The `wa/` folder tells mietc to expect that verdict, so the row should show `ok`.
