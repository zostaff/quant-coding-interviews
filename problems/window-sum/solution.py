import sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n, w, a = xs[0], xs[1], xs[2:]
    cur = sum(a[:w])
    out = [str(cur)]
    for i in range(w, n):
        cur += a[i] - a[i - w]
        out.append(str(cur))
    print(" ".join(out))
if __name__ == '__main__':
    main()
