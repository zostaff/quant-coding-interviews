#include <iostream>
#include <iomanip>
#include <string>

int main() {
    std::string op;
    double a, b, result;
    std::cin >> op >> a >> b;
    if (op == "mul") result = a * b;
    else if (op == "percent") result = a * b / 100.0;
    else if (op == "frac") result = 100.0 * a / b;
    else if (op == "mid") result = (a + b) / 2.0;
    else if (op == "pnl") result = a * b;
    else if (op == "bps") result = 10000.0 * b / a;
    else if (op == "div") result = a / b;
    else return 1;
    std::cout << std::setprecision(15) << result << "\n";
}
