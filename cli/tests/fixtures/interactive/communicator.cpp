#include <bits/stdc++.h>
using namespace std;

int ac() {
    cerr << "AC" << endl;
    return 0;
}

int wa() {
    cerr << "WA" << endl;
    return 0;
}

int main(int argc, char** argv) {
    ifstream tc_in(argv[1]);

    int low, high, target;
    tc_in >> low >> high >> target;
    cout << low << ' ' << high << endl;

    for (int turn = 0; turn < 10; ++turn) {
        int guess;
        if (!(cin >> guess)) return wa();
        if (guess == target) {
            cout << "selamat" << endl;
            return ac();
        }
        cout << (guess < target ? "terlalu kecil" : "terlalu besar") << endl;
    }
    return wa();
}
