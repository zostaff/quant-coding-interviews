#include <iostream>
int main() {
    int n; std::cin >> n;
    long long prev, x, s = 0;
    std::cin >> prev;
    for (int i = 1; i < n; i++) {
        std::cin >> x;
        if (x > prev) s++;
        else if (x < prev) s--;
        prev = x;
    }
    std::cout << s << "\n";
}
