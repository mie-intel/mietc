// One pass: the best product comes from the two largest or the two smallest values.
#include <bits/stdc++.h>
using namespace std;

int main() {
    int n;
    cin >> n;
    const long long INF = LLONG_MAX;
    long long max1 = -INF, max2 = -INF, min1 = INF, min2 = INF;
    for (int i = 0; i < n; i++) {
        long long x;
        cin >> x;
        if (x > max1) max2 = max1, max1 = x;
        else if (x > max2) max2 = x;
        if (x < min1) min2 = min1, min1 = x;
        else if (x < min2) min2 = x;
    }
    cout << max(max1 * max2, min1 * min2) << '\n';
}
