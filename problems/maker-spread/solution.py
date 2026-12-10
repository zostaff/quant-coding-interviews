import sys

def solve(bid, ask, buy_mark, sell_mark):
    return ((buy_mark - bid) + (ask - sell_mark)) / 3.0


if __name__ == "__main__":
    print(solve(*map(float, sys.stdin.read().split())))
