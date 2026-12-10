import sys

def solve(price, change):
    return 10000.0 * change / price


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
