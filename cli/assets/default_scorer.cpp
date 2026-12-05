// mietc default scorer: used when a problem has no scorer.cpp.
// tcframe scorer protocol: scorer <input> <expected> <contestant>; prints AC or WA.
// Compares whitespace-separated tokens, like problem-templates/run.
#include <fstream>
#include <iostream>
#include <string>

int main(int argc, char* argv[]) {
    if (argc < 4) {
        std::cerr << "usage: scorer <input> <expected> <contestant>" << std::endl;
        return 1;
    }
    std::ifstream expected(argv[2]), contestant(argv[3]);
    std::string e, c;
    while (true) {
        bool has_e = static_cast<bool>(expected >> e);
        bool has_c = static_cast<bool>(contestant >> c);
        if (!has_e || !has_c) {
            std::cout << (has_e == has_c ? "AC" : "WA") << std::endl;
            return 0;
        }
        if (e != c) {
            std::cout << "WA" << std::endl;
            return 0;
        }
    }
}
