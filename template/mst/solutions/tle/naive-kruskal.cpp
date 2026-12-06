// Correct but slow: Kruskal that checks for a cycle with a BFS over the edges
// taken so far, O(N) per edge, about O(N * M) in total.
#include <bits/stdc++.h>
using namespace std;

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);
    int n, m;
    cin >> n >> m;
    vector<array<int, 3>> edges(m);
    for (auto& [w, u, v] : edges) cin >> u >> v >> w;
    sort(edges.begin(), edges.end());
    vector<vector<int>> tree(n + 1);
    vector<int> seen(n + 1, -1);
    long long total = 0;
    for (int i = 0; i < m; i++) {
        auto [w, u, v] = edges[i];
        // Is v already reachable from u?
        queue<int> q;
        q.push(u);
        seen[u] = i;
        while (!q.empty() && seen[v] != i) {
            int x = q.front();
            q.pop();
            for (int y : tree[x])
                if (seen[y] != i) seen[y] = i, q.push(y);
        }
        if (seen[v] != i) {
            tree[u].push_back(v);
            tree[v].push_back(u);
            total += w;
        }
    }
    cout << total << '\n';
}
