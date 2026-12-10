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
    long long T, n, x, q = 0; std::cin >> T >> n;
    for (int i = 0; i < n; i++) { std::cin >> x; q += x * x; }
    long long rms = isqrt(q / n);
    std::cout << (rms == 0 ? 0 : (10000 * T) / rms) << "\n";
}
