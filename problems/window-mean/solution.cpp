#include <iostream>
#include <vector>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n, w; std::cin >> n >> w;
    std::vector<long long> a(n);
    for (int i = 0; i < n; i++) std::cin >> a[i];
    long long cur = 0;
    for (int i = 0; i < w; i++) cur += a[i];
    std::cout << (cur / w);
    for (int i = w; i < n; i++) {
        cur += a[i] - a[i - w];
        std::cout << " " << (cur / w);
    }
    std::cout << "\n";
}
