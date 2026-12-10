#include <iostream>
int main() {
    int n; std::cin >> n;
    long long x; std::cin >> x;
    long long best = x, cur = x;
    for (int i = 1; i < n; i++) {
        std::cin >> x;
        cur = x > cur + x ? x : cur + x;
        if (cur > best) best = cur;
    }
    std::cout << best << "\n";
}
