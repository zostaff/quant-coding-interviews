#include <iostream>
#include <map>
#include <string>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n; std::cin >> n;
    std::map<long long, long long> bids, asks;
    for (int i = 0; i < n; i++) {
        std::string side; long long px, qty;
        std::cin >> side >> px >> qty;
        auto &book = side == "B" ? bids : asks;
        if (qty == 0) book.erase(px); else book[px] = qty;
        long long b = bids.empty() ? 0 : bids.rbegin()->first;
        long long a = asks.empty() ? 0 : asks.begin()->first;
        std::cout << b << " " << a << "\n";
    }
}
