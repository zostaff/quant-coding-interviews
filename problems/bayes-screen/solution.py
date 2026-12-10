import sys

def solve(prior, sensitivity, false_positive):
    return prior * sensitivity / (prior * sensitivity + (1.0 - prior) * false_positive)


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
