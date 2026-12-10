#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double start, double cap) {
    return (cap - start) / cap;
}

int main() {
    double start, cap;
    if (!(std::cin >> start >> cap)) return 1;
    std::cout << std::setprecision(15) << solve(start, cap) << "\n";
}
