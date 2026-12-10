import sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n, w, a = xs[0], xs[1], xs[2:]
    s = sum(a[:w])
    q = sum(x * x for x in a[:w])
    out = [str(w * q - s * s)]
    for i in range(w, n):
        s += a[i] - a[i - w]
        q += a[i] * a[i] - a[i - w] * a[i - w]
        out.append(str(w * q - s * s))
    print(" ".join(out))
if __name__ == '__main__':
    main()
