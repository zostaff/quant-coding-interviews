import sys

def solve(p):
    return (1.0 + p) / (p * p)


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
