import sys

def solve(percent, amount):
    return percent * amount / 100.0


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
