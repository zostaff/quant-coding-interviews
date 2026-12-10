#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double prior, double sensitivity, double false_positive) {
    return prior * sensitivity / (prior * sensitivity + (1.0 - prior) * false_positive);
}

int main() {
    double prior, sensitivity, false_positive;
    if (!(std::cin >> prior >> sensitivity >> false_positive)) return 1;
    std::cout << std::setprecision(15) << solve(prior, sensitivity, false_positive) << "\n";
}
