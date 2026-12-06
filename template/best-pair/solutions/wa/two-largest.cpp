// Wrong: ignores that two negative numbers give a positive product.
#include <bits/stdc++.h>
using namespace std;

int main() {
    int n;
    cin >> n;
    vector<long long> a(n);
    for (auto& x : a) cin >> x;
    sort(a.rbegin(), a.rend());
    cout << a[0] * a[1] << '\n';
}
