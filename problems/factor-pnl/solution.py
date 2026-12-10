import sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    k = xs[0]
    e, r = xs[1:1+k], xs[1+k:]
    print(sum(e[i] * r[i] for i in range(k)))
if __name__ == '__main__':
    main()
