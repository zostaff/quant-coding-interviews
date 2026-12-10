#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double p, double rolls) {
    return 1.0 - std::pow(1.0 - p, rolls);
}

int main() {
    double p, rolls;
    if (!(std::cin >> p >> rolls)) return 1;
    std::cout << std::setprecision(15) << solve(p, rolls) << "\n";
}
