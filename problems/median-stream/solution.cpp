#include <iostream>
#include <queue>
#include <vector>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n; std::cin >> n;
    std::priority_queue<long long> lo;
    std::priority_queue<long long, std::vector<long long>, std::greater<long long>> hi;
    for (int i = 0; i < n; i++) {
        long long x; std::cin >> x;
        if (lo.empty() || x <= lo.top()) lo.push(x);
        else hi.push(x);
        if (lo.size() < hi.size()) { lo.push(hi.top()); hi.pop(); }
        else if (lo.size() > hi.size() + 1) { hi.push(lo.top()); lo.pop(); }
        if (i) std::cout << " ";
        std::cout << lo.top();
    }
    std::cout << "\n";
}
