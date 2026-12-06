// Wrong: A + B can reach 4e9, which overflows a 32-bit int.
#include <bits/stdc++.h>
using namespace std;

int main() {
    int a, b;
    cin >> a >> b;
    cout << a + b << '\n';
}
