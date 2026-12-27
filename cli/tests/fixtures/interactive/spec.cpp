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
