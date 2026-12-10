import sys

def solve(quantity, move):
    return quantity * move


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
