#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double numerator, double denominator) {
    return 100.0 * numerator / denominator;
}

int main() {
    double numerator, denominator;
    if (!(std::cin >> numerator >> denominator)) return 1;
    std::cout << std::setprecision(15) << solve(numerator, denominator) << "\n";
}
