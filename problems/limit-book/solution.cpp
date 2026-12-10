#include <iostream>
#include <map>
#include <deque>
#include <unordered_map>
#include <string>
#include <vector>
#include <algorithm>
struct Ord { long long id, qty; };
std::map<long long, std::deque<Ord>> bids, asks;
std::unordered_map<long long, std::pair<char, long long>> loc;
void rest(char side, long long id, long long px, long long qty) {
    if (qty <= 0) return;
    auto &book = side == 'B' ? bids : asks;
    book[px].push_back({id, qty});
    loc[id] = {side, px};
}
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n; std::cin >> n;
    std::vector<std::pair<long long, long long>> trades;
    for (int i = 0; i < n; i++) {
        std::string op; std::cin >> op;
        if (op == "ADD") {
            long long id, px, qty; std::string side;
            std::cin >> id >> side >> px >> qty;
            char s = side[0];
            if (s == 'B') {
                while (qty > 0 && !asks.empty() && asks.begin()->first <= px) {
                    auto it = asks.begin();
                    long long ap = it->first;
                    auto &dq = it->second;
                    while (qty > 0 && !dq.empty()) {
                        long long take = std::min(qty, dq.front().qty);
                        dq.front().qty -= take;
                        qty -= take;
                        trades.push_back({take, ap});
                        if (dq.front().qty == 0) { loc.erase(dq.front().id); dq.pop_front(); }
                    }
                    if (dq.empty()) asks.erase(it);
                }
                rest('B', id, px, qty);
            } else {
                while (qty > 0 && !bids.empty() && bids.rbegin()->first >= px) {
                    auto it = std::prev(bids.end());
                    long long bp = it->first;
                    auto &dq = it->second;
                    while (qty > 0 && !dq.empty()) {
                        long long take = std::min(qty, dq.front().qty);
                        dq.front().qty -= take;
                        qty -= take;
                        trades.push_back({take, bp});
                        if (dq.front().qty == 0) { loc.erase(dq.front().id); dq.pop_front(); }
                    }
                    if (dq.empty()) bids.erase(it);
                }
                rest('S', id, px, qty);
            }
        } else {
            long long id; std::cin >> id;
            auto it = loc.find(id);
            if (it == loc.end()) continue;
            char s = it->second.first;
            long long px = it->second.second;
            loc.erase(it);
            auto &book = s == 'B' ? bids : asks;
            auto &dq = book[px];
            std::deque<Ord> nxt;
            for (auto &o : dq) if (o.id != id) nxt.push_back(o);
            if (nxt.empty()) book.erase(px); else dq.swap(nxt);
        }
    }
    for (auto &t : trades) std::cout << t.first << " " << t.second << "\n";
    if (bids.empty()) std::cout << "BID 0 0\n";
    else {
        long long px = bids.rbegin()->first, q = 0;
        for (auto &o : bids.rbegin()->second) q += o.qty;
        std::cout << "BID " << px << " " << q << "\n";
    }
    if (asks.empty()) std::cout << "ASK 0 0\n";
    else {
        long long px = asks.begin()->first, q = 0;
        for (auto &o : asks.begin()->second) q += o.qty;
        std::cout << "ASK " << px << " " << q << "\n";
    }
}
