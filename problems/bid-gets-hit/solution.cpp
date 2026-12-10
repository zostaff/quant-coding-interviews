#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double bid) {
    return (1.0 + bid) / 2.0 - bid;
}

int main() {
    double bid;
    if (!(std::cin >> bid)) return 1;
    std::cout << std::setprecision(15) << solve(bid) << "\n";
}
