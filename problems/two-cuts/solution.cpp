#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double limit) {
    return 1.0 - 3.0 * std::pow(1.0 - limit, 2.0) + 3.0 * std::pow(1.0 - 2.0 * limit, 2.0);
}

int main() {
    double limit;
    if (!(std::cin >> limit)) return 1;
    std::cout << std::setprecision(15) << solve(limit) << "\n";
}
