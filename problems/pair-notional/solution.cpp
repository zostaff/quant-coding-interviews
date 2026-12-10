#include <iostream>
#include <unordered_map>
#include <vector>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n; long long target; std::cin >> n >> target;
    std::vector<long long> a(n);
    for (int i = 0; i < n; i++) std::cin >> a[i];
    std::unordered_map<long long, int> seen;
    for (int j = 0; j < n; j++) {
        long long need = target - a[j];
        auto it = seen.find(need);
        if (it != seen.end()) { std::cout << it->second << " " << j << "\n"; return 0; }
        if (!seen.count(a[j])) seen[a[j]] = j;
    }
    std::cout << "-1 -1\n";
}
