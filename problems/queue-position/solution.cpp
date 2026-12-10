#include <iostream>
#include <deque>
#include <string>
#include <vector>
int main() {
    int n; std::cin >> n;
    std::deque<std::pair<long long, long long>> q;
    for (int i = 0; i < n; i++) {
        std::string op; std::cin >> op;
        if (op == "ADD") {
            long long id, qty; std::cin >> id >> qty;
            q.push_back({id, qty});
        } else if (op == "CXL") {
            long long id; std::cin >> id;
            std::deque<std::pair<long long, long long>> nxt;
            for (auto &o : q) if (o.first != id) nxt.push_back(o);
            q.swap(nxt);
        } else {
            long long qty; std::cin >> qty;
            while (qty > 0 && !q.empty()) {
                long long take = std::min(qty, q.front().second);
                q.front().second -= take;
                qty -= take;
                if (q.front().second == 0) q.pop_front();
            }
        }
    }
    if (q.empty()) std::cout << "EMPTY\n";
    else for (auto &o : q) std::cout << o.first << " " << o.second << "\n";
}
