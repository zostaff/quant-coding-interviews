#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double p) {
    return p * (1.0 - p) / (p * (1.0 - p) + 0.25);
}

int main() {
    double p;
    if (!(std::cin >> p)) return 1;
    std::cout << std::setprecision(15) << solve(p) << "\n";
}
