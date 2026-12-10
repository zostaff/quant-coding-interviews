import math, sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    T, n, a = xs[0], xs[1], xs[2:]
    q = sum(x * x for x in a)
    rms = math.isqrt(q // n)
    print(0 if rms == 0 else (10000 * T) // rms)
if __name__ == '__main__':
    main()
