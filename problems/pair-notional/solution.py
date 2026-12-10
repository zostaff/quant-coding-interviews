import sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n, target, a = xs[0], xs[1], xs[2:]
    seen = {}
    for j, x in enumerate(a):
        need = target - x
        if need in seen:
            print(seen[need], j)
            return
        if x not in seen:
            seen[x] = j
    print(-1, -1)
if __name__ == '__main__':
    main()
