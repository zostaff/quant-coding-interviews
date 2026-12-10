#include <iostream>
#include <cmath>
#include <vector>
long long isqrt(long long n) {
    if (n <= 0) return 0;
    long long x = (long long) std::sqrt((long double) n);
    while (x + 1 > 0 && (x + 1) <= n / (x + 1)) x++;
    while (x > 0 && x > n / x) x--;
    return x;
}
int main() {
    int n; std::cin >> n;
    std::vector<long long> x(n), y(n);
    for (int i = 0; i < n; i++) std::cin >> x[i];
    for (int i = 0; i < n; i++) std::cin >> y[i];
    long long sx = 0, sy = 0, qx = 0, qy = 0, xy = 0;
    for (int i = 0; i < n; i++) {
        sx += x[i]; sy += y[i];
        qx += x[i] * x[i]; qy += y[i] * y[i];
        xy += x[i] * y[i];
    }
    long long vx = (long long) n * qx - sx * sx;
    long long vy = (long long) n * qy - sy * sy;
    long long num = (long long) n * xy - sx * sy;
    if (vx <= 0 || vy <= 0) { std::cout << 0 << "\n"; return 0; }
    std::cout << (1000 * num) / isqrt(vx * vy) << "\n";
}
