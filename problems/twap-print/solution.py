import sys
def main():
    xs = list(map(int, sys.stdin.read().split()))
    n, a = xs[0], xs[1:]
    print(sum(a) // n)
if __name__ == '__main__':
    main()
