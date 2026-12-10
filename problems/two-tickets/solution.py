import sys

def solve(p):
    return p / (2.0 - p)


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
