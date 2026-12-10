#include <iostream>
#include <vector>
int main() {
    int k; std::cin >> k;
    std::vector<long long> e(k), r(k);
    for (int i = 0; i < k; i++) std::cin >> e[i];
    for (int i = 0; i < k; i++) std::cin >> r[i];
    long long s = 0;
    for (int i = 0; i < k; i++) s += e[i] * r[i];
    std::cout << s << "\n";
}
