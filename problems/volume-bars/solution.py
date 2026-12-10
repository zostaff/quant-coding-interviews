import sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    thr, a = xs[0], xs[2:]
    acc = cnt = 0
    out = []
    for q in a:
        acc += q
        cnt += 1
        if acc >= thr:
            out.append(str(cnt))
            acc = cnt = 0
    print(" ".join(out))
if __name__ == '__main__':
    main()
