#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double left, double right) {
    return left * right;
}

int main() {
    double left, right;
    if (!(std::cin >> left >> right)) return 1;
    std::cout << std::setprecision(15) << solve(left, right) << "\n";
}
