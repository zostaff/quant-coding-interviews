#include <iostream>
#include <vector>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n; std::cin >> n;
    std::vector<long long> sig(n), ret(n);
    for (int i = 0; i < n; i++) std::cin >> sig[i];
    for (int i = 0; i < n; i++) std::cin >> ret[i];
    long long pnl = 0;
    for (int i = 0; i + 1 < n; i++) pnl += sig[i] * ret[i + 1];
    std::cout << pnl << "\n";
}
