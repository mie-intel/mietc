#include <tcframe/runner.hpp>
using namespace tcframe;

#include <bits/stdc++.h>
using namespace std;

class ProblemSpec : public BaseProblemSpec {
  protected:
    void InputFormat() {}

    void OutputFormat() {}

    void StyleConfig() { CustomScorer(); }

    void Constraints() {}

    void Subtask1() {}

  private:
};

class TestSpec : public BaseTestSpec<ProblemSpec> {
  protected:
    void SampleTestCase1() { Subtasks({1}); }

    void SampleTestCase2() { Subtasks({1}); }

    void BeforeTestCase() {}

    void TestGroup1() { Subtasks({1}); }

  private:
};