#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double bid, double ask) {
    return (bid + ask) / 2.0;
}

int main() {
    double bid, ask;
    if (!(std::cin >> bid >> ask)) return 1;
    std::cout << std::setprecision(15) << solve(bid, ask) << "\n";
}
