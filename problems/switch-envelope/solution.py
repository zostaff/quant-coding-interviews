import sys

def solve(count):
    return (count - 1.0) / count


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
