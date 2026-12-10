import sys

def solve(p, rolls):
    return 1.0 - pow(1.0 - p, rolls)


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
