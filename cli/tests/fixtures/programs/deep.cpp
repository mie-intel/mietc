#include <cstdio>
// Recursion depth 10^6, like a DFS on a path graph. Needs a large stack.
int depth(int n) { volatile char pad[64]; pad[0] = (char)n; return n == 0 ? pad[0] : depth(n - 1) + 1 - pad[0] + pad[0]; }
int main() { long long a, b; if (scanf("%lld %lld", &a, &b) != 2) return 1; printf("%lld\n", a + b + depth(1000000) - 1000000); }
