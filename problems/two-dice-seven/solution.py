import sys

def solve(sides, target):
    return (sides - abs(target - sides - 1.0)) / (sides * sides)


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
