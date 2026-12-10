#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double count) {
    return (count - 1.0) / count;
}

int main() {
    double count;
    if (!(std::cin >> count)) return 1;
    std::cout << std::setprecision(15) << solve(count) << "\n";
}
