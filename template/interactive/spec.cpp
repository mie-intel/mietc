#include <tcframe/spec.hpp>
using namespace tcframe;

// The input file holds the hidden number. The solution never sees it: it talks
// to communicator.cpp, which reads this file.
class ProblemSpec : public BaseProblemSpec {
protected:
    int X;

    void InputFormat() { LINE(X); }

    void StyleConfig() { InteractiveEvaluator(); }
    void GradingConfig() {
        TimeLimit(1);
        MemoryLimit(256);
    }

    void Constraints() { CONS(1 <= X && X <= 1000000000); }
};

class TestSpec : public BaseTestSpec<ProblemSpec> {
protected:
    void TestCases() {
        CASE(X = 1);
        CASE(X = 1000000000);
        CASE(X = 500000000);
        CASE(X = 536870912);
        for (int i = 0; i < 6; i++) CASE(X = rnd.nextInt(1, 1000000000));
    }
};
