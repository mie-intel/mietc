#pragma once

#include <cstring>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#ifdef _WIN32
#include <cstdlib>
#include <filesystem>
#else
#include <sys/wait.h>
#endif

#include "ExecutionRequest.hpp"
#include "ExecutionResult.hpp"
#include "tcframe/util.hpp"

using std::ifstream;
using std::ios;
using std::istream;
using std::ofstream;
using std::ostream;
using std::ostringstream;
using std::string;

namespace tcframe {

class OperatingSystem {
private:
    static constexpr const char* ERROR_FILENAME = "__tcframe_error.out";

public:
    virtual ~OperatingSystem() = default;

    virtual istream* openForReading(const string& filename) {
        ifstream* file = new ifstream();
        file->open(filename);
        return file;
    }

    virtual ostream* openForWriting(const string& filename) {
        ofstream* file = new ofstream();
#ifdef _WIN32
        // Binary mode: test data must have LF line endings on every OS.
        file->open(filename, ios::out | ios::binary);
#else
        file->open(filename);
#endif
        return file;
    }

    virtual void closeOpenedStream(ios* stream) {
        delete stream;
    }

#ifdef _WIN32
    virtual void forceMakeDir(const string& dirName) {
        std::filesystem::remove_all(dirName);
        std::filesystem::create_directories(dirName);
    }

    virtual void removeFile(const string& filename) {
        std::error_code ignored;
        std::filesystem::remove_all(filename, ignored);
    }

    // Time and memory limits are not applied on Windows: tcframe only runs the
    // model solution and scorer here; mietc does the limited grading runs.
    virtual ExecutionResult execute(const ExecutionRequest& request) {
        ostringstream sout;
        sout << request.command();
        if (request.inputFilename()) {
            sout << " < \"" << request.inputFilename().value() << "\"";
        }
        if (request.outputFilename()) {
            sout << " 1> \"" << request.outputFilename().value() << "\"";
        } else {
            sout << " 1> NUL";
        }
        sout << " 2> " << ERROR_FILENAME;

        // cmd.exe strips one pair of outer quotes; wrap so inner quotes survive.
        int exitCode = system(("\"" + sout.str() + "\"").c_str());

        ExecutionResultBuilder result;
        result.setExitCode(exitCode);

        istream* errorStream = openForReading(ERROR_FILENAME);
        string errorString = StringUtils::streamToString(errorStream);
        closeOpenedStream(errorStream);
        result.setStandardError(errorString);

        return result.build();
    }
#else
    virtual void forceMakeDir(const string& dirName) {
        runCommand("rm -rf " + dirName);
        runCommand("mkdir -p " + dirName);
    }

    virtual void removeFile(const string& filename) {
        runCommand("rm -rf " + filename);
    }

    virtual ExecutionResult execute(const ExecutionRequest& request) {
        ostringstream sout;

        sout << "{ ";

        if (request.timeLimit()) {
            sout << "ulimit -S -t " << request.timeLimit().value() << "; ";
        }

        // Note: this has no effect on OS X. No known workaround unfortunately.
        if (request.memoryLimit()) {
            sout << "ulimit -S -v " << request.memoryLimit().value() * 1024 << "; ";
        }

        sout << request.command() << "; }";

        if (request.inputFilename()) {
            sout << " < " << request.inputFilename().value();
        }
        if (request.outputFilename()) {
            sout << " 1> " << request.outputFilename().value();
        } else {
            sout << " 1> /dev/null";
        }
        sout << " 2> " << ERROR_FILENAME;

        ExecutionResultBuilder result;

        int exitValue = system(sout.str().c_str());
        int exitStatus = WEXITSTATUS(exitValue);

        if (exitStatus & (1<<7)) {
            result.setExitSignal(WTERMSIG(exitStatus));
        } else {
            result.setExitCode(exitStatus);
        }

        istream* errorStream = openForReading(ERROR_FILENAME);
        string errorString = StringUtils::streamToString(errorStream);
        closeOpenedStream(errorStream);
        result.setStandardError(errorString);

        return result.build();
    }

private:
    static void runCommand(const string& command) {
        // rm/mkdir failures surface later when files are opened; the check
        // only keeps glibc's warn_unused_result quiet ((void) doesn't).
        if (system(command.c_str()) != 0) {
        }
    }
#endif
};

}
