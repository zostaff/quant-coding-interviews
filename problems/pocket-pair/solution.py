import sys

def solve(ranks, suits):
    return (suits - 1.0) / (ranks * suits - 1.0)


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
