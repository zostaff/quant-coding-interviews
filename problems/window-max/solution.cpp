#include <iostream>
#include <deque>
#include <vector>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n, w; std::cin >> n >> w;
    std::vector<long long> a(n);
    for (int i = 0; i < n; i++) std::cin >> a[i];
    std::deque<int> dq;
    bool first = true;
    for (int i = 0; i < n; i++) {
        while (!dq.empty() && a[dq.back()] <= a[i]) dq.pop_back();
        dq.push_back(i);
        if (dq.front() <= i - w) dq.pop_front();
        if (i >= w - 1) {
            if (!first) std::cout << " ";
            first = false;
            std::cout << a[dq.front()];
        }
    }
    std::cout << "\n";
}
