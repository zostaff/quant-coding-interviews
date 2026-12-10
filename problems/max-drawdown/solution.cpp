#include <iostream>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n; std::cin >> n;
    long long peak = 0, best = 0, x;
    for (int i = 0; i < n; i++) {
        std::cin >> x;
        if (i == 0 || x > peak) peak = x;
        if (peak - x > best) best = peak - x;
    }
    std::cout << best << "\n";
}
