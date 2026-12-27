#include <bits/stdc++.h>
using namespace std;

int main() {
    int lo, hi;
    cin >> lo >> hi;
    while (lo <= hi) {
        int mid = (lo + hi) / 2;
        cout << mid << endl;

        string response;
        getline(cin >> ws, response);

        if (response == "terlalu kecil") {
            while(true);
        } else if (response == "terlalu besar") {
            hi = mid-1;
        } else {
            break;
        }
    }
}
