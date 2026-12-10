#include <iostream>
#include <vector>
int main() {
    int n; std::cin >> n;
    std::vector<long long> inv(n), mid(n);
    for (int i = 0; i < n; i++) std::cin >> inv[i];
    for (int i = 0; i < n; i++) std::cin >> mid[i];
    long long s = 0;
    for (int i = 0; i + 1 < n; i++) s += inv[i] * (mid[i+1] - mid[i]);
    std::cout << s << "\n";
}
