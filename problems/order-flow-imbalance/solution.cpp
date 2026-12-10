#include <iostream>
int main() {
    int n; std::cin >> n;
    long long b = 0, s = 0, sign, qty;
    for (int i = 0; i < n; i++) {
        std::cin >> sign >> qty;
        if (sign > 0) b += qty; else s += qty;
    }
    long long net = b - s, gross = b + s;
    long long imb = gross == 0 ? 0 : (10000 * net) / gross;
    std::cout << net << " " << imb << "\n";
}
