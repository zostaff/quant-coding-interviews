#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double prior) {
    return prior / (prior + 0.5 * (1.0 - prior));
}

int main() {
    double prior;
    if (!(std::cin >> prior)) return 1;
    std::cout << std::setprecision(15) << solve(prior) << "\n";
}
