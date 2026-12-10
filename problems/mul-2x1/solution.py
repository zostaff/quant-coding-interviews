import sys

def solve(left, right):
    return left * right


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
