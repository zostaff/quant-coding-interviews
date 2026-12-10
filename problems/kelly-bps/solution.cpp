#include <iostream>
int main() {
    long long p, b; std::cin >> p >> b;
    long long f = p - (10000 - p) * 10000 / b;
    if (f < 0) f = 0;
    if (f > 10000) f = 10000;
    std::cout << f << "\n";
}
