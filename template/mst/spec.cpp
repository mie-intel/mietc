#include <bits/stdc++.h>
#include <tcframe/spec.hpp>
using namespace std;
using namespace tcframe;

class ProblemSpec : public BaseProblemSpec {
protected:
    int N, M;
    vector<int> U, V, W;
    long long ANS;

    void InputFormat() {
        LINE(N, M);
        LINES(U, V, W) % SIZE(M);
    }
    void OutputFormat() { LINE(ANS); }

    void StyleConfig() { CustomScorer(); }
    void GradingConfig() {
        TimeLimit(2);
        MemoryLimit(256);
    }

    void Constraints() {
        CONS(2 <= N && N <= 100000);
        CONS(N - 1 <= M && M <= 200000);
        CONS(validEdges());
        CONS(connected());
    }

private:
    bool validEdges() {
        for (int i = 0; i < M; i++) {
            if (U[i] < 1 || U[i] > N || V[i] < 1 || V[i] > N || U[i] == V[i]) return false;
            if (W[i] < 1 || W[i] > 1000000000) return false;
        }
        return true;
    }

    bool connected() {
        vector<int> parent(N + 1);
        iota(parent.begin(), parent.end(), 0);
        function<int(int)> find = [&](int x) { return parent[x] == x ? x : parent[x] = find(parent[x]); };
        int components = N;
        for (int i = 0; i < M; i++) {
            int a = find(U[i]), b = find(V[i]);
            if (a != b) parent[a] = b, components--;
        }
        return components == 1;
    }
};

class TestSpec : public BaseTestSpec<ProblemSpec> {
protected:
    void SampleTestCase1() {
        Input({"4 5", "1 2 3", "2 3 1", "3 4 4", "4 1 2", "1 3 5"});
        Output({"6"});
    }

    void BeforeTestCase() {
        U.clear();
        V.clear();
        W.clear();
    }

    void TestCases() {
        CASE(N = 2, M = 1, U = {1}, V = {2}, W = {1000000000});
        // Parallel edges between the same two vertices.
        CASE(N = 2, M = 3, U = {1, 2, 1}, V = {2, 1, 2}, W = {5, 3, 9});
        // The three lightest edges form a cycle; the heavy edge is still needed.
        CASE(N = 4, M = 4, U = {1, 2, 1, 3}, V = {2, 3, 3, 4}, W = {1, 1, 1, 100});
        // All weights equal.
        CASE(N = 6, M = 9, randomGraph(1, 1));

        // Largest graphs: the answer reaches about 1e14, beyond 32 bits.
        CASE(N = 100000, M = 99999, pathGraph());
        CASE(N = 100000, M = 200000, randomGraph(1, 1000000000));
        CASE(N = 100000, M = 200000, randomGraph(999990000, 1000000000));
        CASE(N = 100000, M = 200000, randomGraph(1, 10));
    }

private:
    void addEdge(int u, int v, int w) {
        U.push_back(u);
        V.push_back(v);
        W.push_back(w);
    }

    // A long path 1 - 2 - ... - N, in random edge order.
    void pathGraph() {
        vector<int> order(N - 1);
        iota(order.begin(), order.end(), 1);
        rnd.shuffle(order.begin(), order.end());
        for (int i : order) addEdge(i, i + 1, rnd.nextInt(1, 1000000000));
    }

    // A random spanning tree plus random extra edges, with shuffled labels and edge order.
    void randomGraph(int wMin, int wMax) {
        vector<int> label(N + 1);
        iota(label.begin(), label.end(), 0);
        rnd.shuffle(label.begin() + 1, label.end());
        vector<array<int, 3>> edges;
        for (int v = 2; v <= N; v++) edges.push_back({label[rnd.nextInt(1, v - 1)], label[v], rnd.nextInt(wMin, wMax)});
        while ((int)edges.size() < M) {
            int u = rnd.nextInt(1, N), v = rnd.nextInt(1, N);
            if (u != v) edges.push_back({u, v, rnd.nextInt(wMin, wMax)});
        }
        rnd.shuffle(edges.begin(), edges.end());
        for (auto& e : edges) addEdge(e[0], e[1], e[2]);
    }
};
