import sys

def solve(bid):
    return (1.0 + bid) / 2.0 - bid


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
