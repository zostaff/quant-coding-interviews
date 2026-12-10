import sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n = xs[0]
    notional = size = 0
    i = 1
    for _ in range(n):
        px, qty = xs[i], xs[i+1]
        i += 2
        notional += px * qty
        size += qty
    print(notional // size)
if __name__ == '__main__':
    main()
