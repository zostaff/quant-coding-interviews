#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double sides) {
    return (sides + 1.0) * (4.0 * sides - 1.0) / (6.0 * sides);
}

int main() {
    double sides;
    if (!(std::cin >> sides)) return 1;
    std::cout << std::setprecision(15) << solve(sides) << "\n";
}
