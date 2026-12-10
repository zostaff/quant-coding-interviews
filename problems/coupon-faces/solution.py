import sys

def solve(sides):
    return sum(sides / k for k in range(1, int(sides) + 1))


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
