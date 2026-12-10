import sys

def solve(dividend, divisor):
    return dividend / divisor


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
