import sys
def tdiv(a, b):
    if b == 0: return 0
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n = xs[0]
    b = s = 0
    i = 1
    for _ in range(n):
        sign, qty = xs[i], xs[i+1]
        i += 2
        if sign > 0: b += qty
        else: s += qty
    net = b - s
    gross = b + s
    print(net, tdiv(10000 * net, gross))
if __name__ == '__main__':
    main()
