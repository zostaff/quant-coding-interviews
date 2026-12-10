#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double percent, double amount) {
    return percent * amount / 100.0;
}

int main() {
    double percent, amount;
    if (!(std::cin >> percent >> amount)) return 1;
    std::cout << std::setprecision(15) << solve(percent, amount) << "\n";
}
