import sys
def main():
    p, b = map(int, sys.stdin.read().split())
    f = p - (10000 - p) * 10000 // b
    if f < 0: f = 0
    if f > 10000: f = 10000
    print(f)
if __name__ == '__main__':
    main()
