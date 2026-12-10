import sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n = xs[0]
    inv = xs[1:1+n]
    mid = xs[1+n:]
    print(sum(inv[i] * (mid[i+1] - mid[i]) for i in range(n-1)))
if __name__ == '__main__':
    main()
