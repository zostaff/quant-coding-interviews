#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double aces, double red_cards) {
    return aces / red_cards;
}

int main() {
    double aces, red_cards;
    if (!(std::cin >> aces >> red_cards)) return 1;
    std::cout << std::setprecision(15) << solve(aces, red_cards) << "\n";
}
