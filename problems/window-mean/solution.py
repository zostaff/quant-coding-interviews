import sys
def tdiv(a, b):
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n, w, a = xs[0], xs[1], xs[2:]
    cur = sum(a[:w])
    out = [str(tdiv(cur, w))]
    for i in range(w, n):
        cur += a[i] - a[i - w]
        out.append(str(tdiv(cur, w)))
    print(" ".join(out))
if __name__ == '__main__':
    main()
