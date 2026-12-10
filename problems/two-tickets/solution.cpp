#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double p) {
    return p / (2.0 - p);
}

int main() {
    double p;
    if (!(std::cin >> p)) return 1;
    std::cout << std::setprecision(15) << solve(p) << "\n";
}
