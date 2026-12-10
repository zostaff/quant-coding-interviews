#include <iostream>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n; std::cin >> n;
    long long notional = 0, size = 0, px, qty;
    for (int i = 0; i < n; i++) {
        std::cin >> px >> qty;
        notional += px * qty;
        size += qty;
    }
    std::cout << (notional / size) << "\n";
}
