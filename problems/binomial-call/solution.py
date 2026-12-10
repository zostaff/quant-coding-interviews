import sys
def main():
    S, K, n, u, d, p = map(int, sys.stdin.read().split())
    den = 10 ** n
    num = 0
    for k in range(n + 1):
        c = 1
        for i in range(k):
            c = c * (n - i) // (i + 1)
        w = c * (p ** k) * ((10 - p) ** (n - k))
        spot = S + k * u - (n - k) * d
        payoff = spot - K if spot > K else 0
        num += payoff * w
    print((num + den // 2) // den)
if __name__ == "__main__":
    main()
