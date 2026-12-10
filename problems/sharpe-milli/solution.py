import math, sys
def tdiv(a, b):
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q
def main():
    a = list(map(int, sys.stdin.read().split()))[1:]
    n = len(a)
    s = sum(a)
    q = sum(x * x for x in a)
    num = n * q - s * s
    if num <= 0:
        print(0)
    else:
        print(tdiv(1000 * s, math.isqrt(num)))
if __name__ == '__main__':
    main()
