import sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n, a = xs[0], xs[1:]
    peak = a[0]
    best = 0
    for x in a:
        if x > peak: peak = x
        d = peak - x
        if d > best: best = d
    print(best)
if __name__ == '__main__':
    main()
