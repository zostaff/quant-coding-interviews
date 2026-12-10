import sys

def solve(p):
    return p * (1.0 - p) / (p * (1.0 - p) + 0.25)


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
