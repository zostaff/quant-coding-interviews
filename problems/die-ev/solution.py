import sys

def solve(sides):
    return (sides + 1.0) / 2.0


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
