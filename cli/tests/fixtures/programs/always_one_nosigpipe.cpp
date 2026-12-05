#include <csignal>
#include <iostream>
// Keeps writing after the communicator is gone, like any program on Windows
// (no SIGPIPE there). On Linux, ignore SIGPIPE to get the same behaviour.
int main() {
#ifdef SIGPIPE
    std::signal(SIGPIPE, SIG_IGN);
#endif
    while (true) std::cout << 1 << std::endl;
}
