#include <cstdio>
#include <cstring>
int main() { static char line[1025]; memset(line, 120, 1024); line[1024] = 10; for (int i = 0; i < 50 * 1024; i++) fwrite(line, 1, 1025, stdout); }
