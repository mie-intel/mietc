// Wrong: jumps in steps of 1e7, then walks one by one. Far more than 30 queries.
#include <bits/stdc++.h>
using namespace std;

string ask(long long y) {
    cout << "? " << y << endl;
    string r;
    cin >> r;
    return r;
}

int main() {
    long long y = 1;
    while (y + 10000000 <= 1000000000 && ask(y + 10000000) != "<") y += 10000000;
    while (ask(y) != "=") y++;
    cout << "! " << y << endl;
}
