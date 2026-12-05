#include <cstdio>
#include <cstring>
#include <cstdlib>
int main() { size_t n = 512u << 20; char* p = (char*)malloc(n); if (!p) return 1; memset(p, 1, n); long long a, b; scanf("%lld %lld", &a, &b); printf("%lld\n", a + b + p[n - 1] - 1); }
