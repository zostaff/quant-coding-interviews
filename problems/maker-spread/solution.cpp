#include <cmath>
#include <iomanip>
#include <iostream>

double solve(double bid, double ask, double buy_mark, double sell_mark) {
    return ((buy_mark - bid) + (ask - sell_mark)) / 3.0;
}

int main() {
    double bid, ask, buy_mark, sell_mark;
    if (!(std::cin >> bid >> ask >> buy_mark >> sell_mark)) return 1;
    std::cout << std::setprecision(15) << solve(bid, ask, buy_mark, sell_mark) << "\n";
}
