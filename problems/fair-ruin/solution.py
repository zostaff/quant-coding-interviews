import sys

def solve(start, cap):
    return (cap - start) / cap


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
