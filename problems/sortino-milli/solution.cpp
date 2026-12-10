#include <iostream>
#include <cmath>
long long isqrt(long long n) {
    if (n <= 0) return 0;
    long long x = (long long) std::sqrt((long double) n);
    while (x + 1 > 0 && (x + 1) <= n / (x + 1)) x++;
    while (x > 0 && x > n / x) x--;
    return x;
}
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n; std::cin >> n;
    long long s = 0, d = 0, x;
    for (int i = 0; i < n; i++) {
        std::cin >> x; s += x;
        if (x < 0) d += x * x;
    }
    if (d <= 0) { std::cout << 0 << "\n"; return 0; }
    std::cout << (1000 * s) / isqrt((long long) n * d) << "\n";
}
