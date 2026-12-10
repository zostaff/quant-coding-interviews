#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double p) {
    return (1.0 + p) / (p * p);
}

int main() {
    double p;
    if (!(std::cin >> p)) return 1;
    std::cout << std::setprecision(15) << solve(p) << "\n";
}
