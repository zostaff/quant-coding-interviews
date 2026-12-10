import sys

def solve(numerator, denominator):
    return 100.0 * numerator / denominator


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
