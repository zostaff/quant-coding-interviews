#include <iostream>
#include <list>
#include <unordered_map>
#include <string>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int cap, n; std::cin >> cap >> n;
    std::list<std::pair<long long, long long>> order;
    std::unordered_map<long long, std::list<std::pair<long long, long long>>::iterator> pos;
    for (int i = 0; i < n; i++) {
        std::string op; std::cin >> op;
        if (op == "PUT") {
            long long k, v; std::cin >> k >> v;
            auto it = pos.find(k);
            if (it != pos.end()) {
                order.erase(it->second);
                order.push_back({k, v});
                pos[k] = std::prev(order.end());
            } else {
                if ((int) order.size() == cap) {
                    pos.erase(order.front().first);
                    order.pop_front();
                }
                order.push_back({k, v});
                pos[k] = std::prev(order.end());
            }
        } else {
            long long k; std::cin >> k;
            auto it = pos.find(k);
            if (it == pos.end()) std::cout << "-1\n";
            else {
                long long v = it->second->second;
                order.erase(it->second);
                order.push_back({k, v});
                pos[k] = std::prev(order.end());
                std::cout << v << "\n";
            }
        }
    }
}
