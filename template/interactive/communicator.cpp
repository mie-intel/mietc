// Plays the judge. Usage: communicator <input file>.
// Reads the solution's queries on stdin, answers on stdout, and prints the
// verdict (AC or WA) on stderr.
#include <bits/stdc++.h>
using namespace std;

const int MAX_QUERIES = 30;

int verdict(const char* v) {
    cerr << v << endl;
    return 0;
}

int main(int argc, char** argv) {
    ifstream in(argv[1]);
    long long x;
    in >> x;

    int queries = 0;
    string op;
    long long y;
    while (cin >> op >> y) {
        if (op == "!") return verdict(y == x ? "AC" : "WA");
        if (op != "?" || ++queries > MAX_QUERIES) return verdict("WA");
        cout << (x < y ? "<" : x > y ? ">" : "=") << endl;
    }
    // The solution stopped without giving an answer.
    return verdict("WA");
}
