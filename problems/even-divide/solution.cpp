#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double dividend, double divisor) {
    return dividend / divisor;
}

int main() {
    double dividend, divisor;
    if (!(std::cin >> dividend >> divisor)) return 1;
    std::cout << std::setprecision(15) << solve(dividend, divisor) << "\n";
}
