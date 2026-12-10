#include <iostream>
int main() {
    long long S, K, n, u, d, p;
    std::cin >> S >> K >> n >> u >> d >> p;
    long long den = 1;
    for (int i = 0; i < n; i++) den *= 10;
    long long num = 0;
    for (int k = 0; k <= n; k++) {
        long long c = 1;
        for (int i = 0; i < k; i++) c = c * (n - i) / (i + 1);
        long long w = c;
        for (int i = 0; i < k; i++) w *= p;
        for (int i = 0; i < n - k; i++) w *= (10 - p);
        long long spot = S + k * u - (n - k) * d;
        long long payoff = spot > K ? spot - K : 0;
        num += payoff * w;
    }
    std::cout << (num + den / 2) / den << "\n";
}
