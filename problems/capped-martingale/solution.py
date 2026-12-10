import sys

def solve(p, cap):
    return 1.0 - pow(2.0 * (1.0 - p), cap)


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
