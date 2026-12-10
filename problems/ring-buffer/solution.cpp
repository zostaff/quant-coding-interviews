#include <iostream>
#include <string>
#include <vector>
int main() {
    int cap, n; std::cin >> cap >> n;
    std::vector<long long> buf(cap);
    int head = 0, tail = 0, size = 0;
    for (int i = 0; i < n; i++) {
        std::string op; std::cin >> op;
        if (op == "PUSH") {
            long long x; std::cin >> x;
            if (size == cap) std::cout << "FULL\n";
            else { buf[tail] = x; tail = (tail + 1) % cap; size++; std::cout << "OK\n"; }
        } else if (size == 0) std::cout << "EMPTY\n";
        else { std::cout << buf[head] << "\n"; head = (head + 1) % cap; size--; }
    }
}
