import sys

def solve(sides):
    return (sides + 1.0) * (4.0 * sides - 1.0) / (6.0 * sides)


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
