import math, sys
def tdiv(a, b):
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n = xs[0]
    x, y = xs[1:1+n], xs[1+n:]
    sx, sy = sum(x), sum(y)
    qx = sum(v*v for v in x)
    qy = sum(v*v for v in y)
    xy = sum(x[i]*y[i] for i in range(n))
    vx = n * qx - sx * sx
    vy = n * qy - sy * sy
    num = n * xy - sx * sy
    if vx <= 0 or vy <= 0:
        print(0)
    else:
        print(tdiv(1000 * num, math.isqrt(vx * vy)))
if __name__ == '__main__':
    main()
