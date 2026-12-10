import sys

def solve(sides):
    return sum(max(face, (sides + 1) / 2) for face in range(1, int(sides) + 1)) / sides


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
