import sys

def solve(aces, red_cards):
    return aces / red_cards


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
