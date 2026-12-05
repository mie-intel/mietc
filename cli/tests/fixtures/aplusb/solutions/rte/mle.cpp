#include <cstdio>
#include <cstdlib>
int main() {
    size_t n = 512u << 20;
    volatile char* p = (volatile char*)malloc(n);
    if (!p) return 1;
    for (size_t i = 0; i < n; i += 4096) p[i] = 1;
    long long a, b;
    if (scanf("%lld %lld", &a, &b) != 2) return 1;
    printf("%lld\n", a + b + p[n - 4096] - 1);
}
