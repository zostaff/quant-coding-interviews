#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double sides, double target) {
    return (sides - std::abs(target - sides - 1.0)) / (sides * sides);
}

int main() {
    double sides, target;
    if (!(std::cin >> sides >> target)) return 1;
    std::cout << std::setprecision(15) << solve(sides, target) << "\n";
}
