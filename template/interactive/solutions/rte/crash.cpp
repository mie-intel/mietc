// Crashes (abort) after the first answer.
#include <bits/stdc++.h>
using namespace std;

int main() {
    cout << "? 500000000" << endl;
    string r;
    cin >> r;
    abort();
}
