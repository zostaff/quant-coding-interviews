#include <iostream>
int main() {
    long long thr, n, q, acc = 0, cnt = 0;
    std::cin >> thr >> n;
    bool first = true;
    for (int i = 0; i < n; i++) {
        std::cin >> q;
        acc += q; cnt++;
        if (acc >= thr) {
            if (!first) std::cout << " ";
            first = false;
            std::cout << cnt;
            acc = cnt = 0;
        }
    }
    std::cout << "\n";
}
