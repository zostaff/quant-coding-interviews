import sys

def solve(bid, ask):
    return (bid + ask) / 2.0


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
