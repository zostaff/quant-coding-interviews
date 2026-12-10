#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double quantity, double move) {
    return quantity * move;
}

int main() {
    double quantity, move;
    if (!(std::cin >> quantity >> move)) return 1;
    std::cout << std::setprecision(15) << solve(quantity, move) << "\n";
}
