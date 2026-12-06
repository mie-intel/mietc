#include <bits/stdc++.h>
#include <tcframe/spec.hpp>
using namespace std;
using namespace tcframe;

class ProblemSpec : public BaseProblemSpec {
protected:
    int N;
    vector<long long> A;
    long long ANS;

    void InputFormat() {
        LINE(N);
        LINE(A % SIZE(N));
    }
    void OutputFormat() { LINE(ANS); }

    void StyleConfig() { CustomScorer(); }
    void GradingConfig() {
        TimeLimit(1);
        MemoryLimit(64);
    }

    void Constraints() {
        CONS(2 <= N && N <= 100000);
        CONS((int)A.size() == N);
        CONS(eachElementBetween(A, -1000000, 1000000));
    }

private:
    static bool eachElementBetween(const vector<long long>& v, long long lo, long long hi) {
        return all_of(v.begin(), v.end(), [&](long long x) { return lo <= x && x <= hi; });
    }
};

class TestSpec : public BaseTestSpec<ProblemSpec> {
protected:
    void SampleTestCase1() {
        Input({"4", "4 -2 3 1"});
        Output({"12"});
    }

    void BeforeTestCase() { A.clear(); }

    void TestCases() {
        // Smallest N.
        CASE(N = 2, A = {-1000000, 1000000});
        CASE(N = 2, A = {0, -5});
        // 1e6 * 1e6 = 1e12 overflows a 32-bit int.
        CASE(N = 2, A = {1000000, 1000000});
        // The best pair is two negatives: taking the two largest values is wrong.
        CASE(N = 4, A = {-1000000, -999999, 1, 2});
        CASE(N = 5, A = {-7, -3, -1, -2, -9});
        CASE(N = 3, A = {0, 0, -1});

        // Largest N: these also make an O(N^2) solution too slow.
        CASE(N = 100000, randomArray(-1000000, 1000000));
        CASE(N = 100000, randomArray(-1000000, -1));
        CASE(N = 100000, randomArray(1, 1000000));
        CASE(N = 100000, randomArray(-1000000, 1000000), A[0] = -1000000, A[1] = -1000000);
    }

private:
    void randomArray(long long lo, long long hi) {
        A.resize(N);
        for (long long& x : A) x = rnd.nextLongLong(lo, hi);
    }
};
