import sys


def solve(op, a, b):
    if op == "mul":
        return a * b
    if op == "percent":
        return a * b / 100.0
    if op == "frac":
        return 100.0 * a / b
    if op == "mid":
        return (a + b) / 2.0
    if op == "pnl":
        return a * b
    if op == "bps":
        return 10000.0 * b / a
    if op == "div":
        return a / b
    raise ValueError(op)


if __name__ == "__main__":
    op, a, b = sys.stdin.read().split()
    print(solve(op, float(a), float(b)))
