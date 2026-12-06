#include <tcframe/spec.hpp>
using namespace tcframe;

class ProblemSpec : public BaseProblemSpec {
protected:
    long long A, B;
    long long S;

    void InputFormat() { LINE(A, B); }
    void OutputFormat() { LINE(S); }

    void StyleConfig() { CustomScorer(); }
    void GradingConfig() {
        TimeLimit(1);
        MemoryLimit(256);
    }

    void Constraints() {
        CONS(1 <= A && A <= 2000000000);
        CONS(1 <= B && B <= 2000000000);
    }
};

class TestSpec : public BaseTestSpec<ProblemSpec> {
protected:
    void SampleTestCase1() {
        Input({"2 8"});
        Output({"10"});
    }

    void TestCases() {
        // A + B reaches 4e9, more than a 32-bit int holds (about 2.1e9).
        CASE(A = 1, B = 1);
        CASE(A = 2000000000, B = 2000000000);
        CASE(A = 2000000000, B = 1);
        CASE(A = 1073741824, B = 1073741824);

        for (int i = 0; i < 6; i++) {
            CASE(A = rnd.nextLongLong(1, 2000000000), B = rnd.nextLongLong(1, 2000000000));
        }
    }
};
