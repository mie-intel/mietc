#pragma once

#include <stdexcept>
#include <string>
#ifndef _WIN32
#include <sys/signal.h>
#endif
#include <utility>

#include "../EvaluationOptions.hpp"
#include "CommunicationResult.hpp"
#include "tcframe/runner/os.hpp"
#include "tcframe/runner/verdict.hpp"
#include "tcframe/util.hpp"

using std::move;
using std::runtime_error;
using std::string;

namespace tcframe {

class Communicator {
private:
    static constexpr const char* COMMUNICATION_PIPE_FILENAME = "__tcframe_communication.pipe";

    OperatingSystem* os_;
    TestCaseVerdictParser* testCaseVerdictParser_;
    string communicatorCommand_;

public:
    virtual ~Communicator() = default;

    Communicator(OperatingSystem* os, TestCaseVerdictParser* testCaseVerdictParser, string communicatorCommand)
            : os_(os)
            , testCaseVerdictParser_(testCaseVerdictParser)
            , communicatorCommand_(move(communicatorCommand)) {}

    virtual CommunicationResult communicate(const string& inputFilename, const EvaluationOptions& options) {
#ifdef _WIN32
        (void) inputFilename;
        (void) options;
        throw runtime_error("interactive grading via tcframe is not supported on Windows; use mietc grade");
#else
        string communicationCommand = string()
                + "rm -f " + COMMUNICATION_PIPE_FILENAME + " && "
                + "mkfifo " + COMMUNICATION_PIPE_FILENAME + " && "
                + communicatorCommand_ + " " + inputFilename + " < " + COMMUNICATION_PIPE_FILENAME
                + " | "
                + options.solutionCommand() + " > " + COMMUNICATION_PIPE_FILENAME;

        auto request = ExecutionRequestBuilder()
                .setCommand(communicationCommand);

        if (options.timeLimit()) {
            request.setTimeLimit(options.timeLimit().value());
        }
        if (options.memoryLimit()) {
            request.setMemoryLimit(options.memoryLimit().value());
        }

        ExecutionResult executionResult = ignoreSIGPIPE(os_->execute(request.build()));

        TestCaseVerdict verdict;
        optional<TestCaseVerdict> maybeVerdict = testCaseVerdictParser_->parseExecutionResult(executionResult);

        if (maybeVerdict) {
            verdict = maybeVerdict.value();
        } else {
            istream* output = new istringstream(executionResult.standardError());
            try {
                verdict = testCaseVerdictParser_->parseStream(output);
                executionResult = ignoreStderr(executionResult);
            } catch (runtime_error& e) {
                verdict = TestCaseVerdict(Verdict::err());
                executionResult = ExecutionResultBuilder(executionResult)
                        .setStandardError(e.what())
                        .build();
            }
        }

        return {verdict, executionResult};
#endif
    }

private:
#ifndef _WIN32
    static ExecutionResult ignoreSIGPIPE(const ExecutionResult& executionResult) {
        if (executionResult.exitSignal() == optional<int>(SIGPIPE)) {
            return ExecutionResultBuilder(executionResult)
                    .setExitCode(0)
                    .build();
        }
        return executionResult;
    }
#endif

    static ExecutionResult ignoreStderr(const ExecutionResult& executionResult) {
        return ExecutionResultBuilder(executionResult)
                .setStandardError("")
                .build();
    }
};

}
