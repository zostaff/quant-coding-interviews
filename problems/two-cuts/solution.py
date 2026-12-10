import sys

def solve(limit):
    return 1.0 - 3.0 * pow(1.0 - limit, 2.0) + 3.0 * pow(1.0 - 2.0 * limit, 2.0)


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
