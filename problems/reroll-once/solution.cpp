#include <algorithm>
#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double sides) {
    double result = 0;
    for (int k = 1; k <= sides; ++k) result += std::max(double(k), (sides + 1) / 2) / sides;
    return result;
}

int main() {
    double sides;
    if (!(std::cin >> sides)) return 1;
    std::cout << std::setprecision(15) << solve(sides) << "\n";
}
