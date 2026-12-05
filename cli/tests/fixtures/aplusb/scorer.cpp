#include <fstream>
#include <iostream>

int main(int argc, char* argv[]) {
    std::ifstream expected(argv[2]), contestant(argv[3]);
    long long e, c;
    if (!(expected >> e) || !(contestant >> c) || e != c) {
        std::cout << "WA" << std::endl;
    } else {
        std::cout << "AC" << std::endl;
    }
}
