#include <iostream>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n; std::cin >> n;
    long long cheap, x, best = 0;
    std::cin >> cheap;
    for (int i = 1; i < n; i++) {
        std::cin >> x;
        if (x - cheap > best) best = x - cheap;
        if (x < cheap) cheap = x;
    }
    std::cout << best << "\n";
}
