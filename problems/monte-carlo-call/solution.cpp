#include <iostream>
#include <cstdint>
int main() {
    long long seed, N, steps, S, K;
    std::cin >> seed >> N >> steps >> S >> K;
    uint64_t state = (uint64_t) seed & 0x7fffffffULL;
    long long total = 0;
    for (long long i = 0; i < N; i++) {
        long long spot = S;
        for (long long j = 0; j < steps; j++) {
            state = (1664525ULL * state + 1013904223ULL) & 0x7fffffffULL;
            spot += (long long) (state % 3) - 1;
        }
        if (spot > K) total += spot - K;
    }
    std::cout << (total / N) << "\n";
}
