#include <iostream>
#include <vector>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    long long n, w; std::cin >> n >> w;
    std::vector<long long> a(n);
    for (int i = 0; i < n; i++) std::cin >> a[i];
    long long s = 0, q = 0;
    for (int i = 0; i < w; i++) { s += a[i]; q += a[i] * a[i]; }
    std::cout << (w * q - s * s);
    for (int i = w; i < n; i++) {
        s += a[i] - a[i - w];
        q += a[i] * a[i] - a[i - w] * a[i - w];
        std::cout << " " << (w * q - s * s);
    }
    std::cout << "\n";
}
