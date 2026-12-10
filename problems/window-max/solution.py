import sys
from collections import deque
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n, w, a = xs[0], xs[1], xs[2:]
    dq = deque()
    out = []
    for i, x in enumerate(a):
        while dq and a[dq[-1]] <= x:
            dq.pop()
        dq.append(i)
        if dq[0] <= i - w:
            dq.popleft()
        if i >= w - 1:
            out.append(str(a[dq[0]]))
    print(" ".join(out))
if __name__ == '__main__':
    main()
