import sys
def main():
    seed, N, steps, S, K = map(int, sys.stdin.read().split())
    state = seed & 0x7fffffff
    total = 0
    for _ in range(N):
        spot = S
        for _ in range(steps):
            state = (1664525 * state + 1013904223) & 0x7fffffff
            spot += (state % 3) - 1
        total += spot - K if spot > K else 0
    print(total // N)
if __name__ == "__main__":
    main()
