// Wrong: the N-1 lightest edges can contain a cycle and miss a vertex.
#include <bits/stdc++.h>
using namespace std;

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);
    int n, m;
    cin >> n >> m;
    vector<int> w(m);
    for (int i = 0; i < m; i++) {
        int u, v;
        cin >> u >> v >> w[i];
    }
    sort(w.begin(), w.end());
    cout << accumulate(w.begin(), w.begin() + (n - 1), 0LL) << '\n';
}
