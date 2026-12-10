#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double price, double change) {
    return 10000.0 * change / price;
}

int main() {
    double price, change;
    if (!(std::cin >> price >> change)) return 1;
    std::cout << std::setprecision(15) << solve(price, change) << "\n";
}
