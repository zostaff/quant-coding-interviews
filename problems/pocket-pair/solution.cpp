#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double ranks, double suits) {
    return (suits - 1.0) / (ranks * suits - 1.0);
}

int main() {
    double ranks, suits;
    if (!(std::cin >> ranks >> suits)) return 1;
    std::cout << std::setprecision(15) << solve(ranks, suits) << "\n";
}
