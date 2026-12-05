#include <tcframe/spec.hpp>
using namespace tcframe;

class ProblemSpec : public BaseProblemSpec {
protected:
    int A, B;
    long long S;

    void InputFormat() { LINE(A, B); }
    void OutputFormat() { LINE(S); }
    void StyleConfig() { CustomScorer(); }
    void GradingConfig() { TimeLimit(1); MemoryLimit(256); }
    void Constraints() {}
    void Subtask1() {
        CONS(1 <= A && A <= 1000000000);
        CONS(1 <= B && B <= 1000000000);
    }
};

class TestSpec : public BaseTestSpec<ProblemSpec> {
protected:
    void SampleTestCase1() {
        Subtasks({1});
        Input({"2 8"});
        Output({"10"});
    }
    void TestGroup1() {
        Subtasks({1});
        CASE(A = 1, B = 1);
        CASE(A = 1000000000, B = 1000000000);
        CASE(A = 123456, B = 654321);
    }
};
