import sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n = xs[0]
    sig = xs[1:1+n]
    ret = xs[1+n:]
    print(sum(sig[i] * ret[i+1] for i in range(n-1)))
if __name__ == '__main__':
    main()
