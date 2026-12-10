#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double p, double cap) {
    return 1.0 - std::pow(2.0 * (1.0 - p), cap);
}

int main() {
    double p, cap;
    if (!(std::cin >> p >> cap)) return 1;
    std::cout << std::setprecision(15) << solve(p, cap) << "\n";
}
