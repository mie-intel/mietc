#include <csignal>
#include <iostream>
// Like Windows: no SIGPIPE, so writes to a closed pipe just fail and it loops on.
int main() { std::signal(SIGPIPE, SIG_IGN); while (true) std::cout << 1 << std::endl; }
