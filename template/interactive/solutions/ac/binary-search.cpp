// Also correct: binary search on the half-open range [lo, hi).
#include <bits/stdc++.h>
using namespace std;

int main() {
    long long lo = 1, hi = 1000000001;
    while (hi - lo > 1) {
        long long mid = (lo + hi) / 2;
        cout << "? " << mid << endl;
        string r;
        cin >> r;
        if (r == "=") {
            lo = mid;
            break;
        }
        if (r == "<") hi = mid;
        else lo = mid + 1;
    }
    cout << "! " << lo << endl;
}
