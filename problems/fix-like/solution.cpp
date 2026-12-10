#include <iostream>
#include <sstream>
#include <string>
#include <unordered_map>
int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    int n; std::cin >> n;
    std::string line;
    std::getline(std::cin, line);
    const char *want[] = {"35", "55", "54", "38", "44"};
    for (int i = 0; i < n; i++) {
        std::getline(std::cin, line);
        std::unordered_map<std::string, std::string> fields;
        std::stringstream ss(line);
        std::string part;
        while (std::getline(ss, part, '|')) {
            auto eq = part.find('=');
            if (eq != std::string::npos) fields[part.substr(0, eq)] = part.substr(eq + 1);
        }
        for (int k = 0; k < 5; k++) {
            if (k) std::cout << " ";
            auto it = fields.find(want[k]);
            std::cout << (it == fields.end() ? "-" : it->second);
        }
        std::cout << "\n";
    }
}
