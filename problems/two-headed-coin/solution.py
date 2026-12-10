import sys

def solve(prior):
    return prior / (prior + 0.5 * (1.0 - prior))


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
