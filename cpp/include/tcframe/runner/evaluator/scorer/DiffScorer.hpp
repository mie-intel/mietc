#pragma once

#include <algorithm>
#include <istream>
#include <string>

#include "Scorer.hpp"
#include "ScoringResult.hpp"
#include "tcframe/runner/os.hpp"
#include "tcframe/runner/verdict.hpp"
#include "tcframe/util.hpp"

using std::istream;
using std::string;

namespace tcframe {

class DiffScorer : public Scorer {
private:
    OperatingSystem* os_;

public:
    virtual ~DiffScorer() = default;

    explicit DiffScorer(OperatingSystem* os)
            : os_(os) {}

#ifdef _WIN32
    // No diff/head/dev-null on Windows: compare in-process, ignoring '\r'.
    ScoringResult score(const string&, const string& outputFilename, const string& evaluationFilename) {
        string expected = readWithoutCarriageReturns(outputFilename);
        string received = readWithoutCarriageReturns(evaluationFilename);

        TestCaseVerdict verdict = TestCaseVerdict(Verdict::ac());
        string diff;
        if (expected != received) {
            verdict = TestCaseVerdict(Verdict::wa());
            diff = "Diff:\n(expected) " + firstLine(expected) + "\n(received) " + firstLine(received) + "\n";
        }
        auto executionResult = ExecutionResultBuilder()
                .setExitCode(0)
                .setStandardError(diff)
                .build();
        return {verdict, executionResult};
    }

private:
    string readWithoutCarriageReturns(const string& filename) {
        istream* in = os_->openForReading(filename);
        string text = StringUtils::streamToString(in);
        os_->closeOpenedStream(in);
        text.erase(std::remove(text.begin(), text.end(), '\r'), text.end());
        return text;
    }

    static string firstLine(const string& text) {
        return text.substr(0, text.find('\n'));
    }
#else
    ScoringResult score(const string&, const string& outputFilename, const string& evaluationFilename) {
        string scoringCommand = string()
                + "diff --brief " + outputFilename + " " + evaluationFilename + " > /dev/null"
                + " || "
                + "( "
                + "echo 'Diff:'; "
                + "diff "
                + "--unchanged-line-format=' %.2dn    %L' "
                + "--old-line-format='(expected) [line %.2dn]    %L' "
                + "--new-line-format='(received) [line %.2dn]    %L' "
                + outputFilename + " " + evaluationFilename
                + " | head -n 10"
                + " )";

        ExecutionResult executionResult = os_->execute(ExecutionRequestBuilder()
                .setCommand(scoringCommand)
                .setOutputFilename(SCORING_OUT_FILENAME)
                .build());
        istream* output = os_->openForReading(SCORING_OUT_FILENAME);
        string diff = StringUtils::streamToString(output);
        os_->closeOpenedStream(output);

        TestCaseVerdict verdict;
        if (diff.empty()) {
            verdict = TestCaseVerdict(Verdict::ac());
        } else {
            verdict = TestCaseVerdict(Verdict::wa());
        }

        // TODO(fushar): Figure out how to directly output the diff to the standard error.
        auto newExecutionResult = ExecutionResultBuilder(executionResult)
                .setStandardError(diff)
                .build();

        return {verdict, newExecutionResult};
    }
#endif
};

}
