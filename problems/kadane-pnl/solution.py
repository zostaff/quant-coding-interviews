import sys
def main():
    a = list(map(int, sys.stdin.read().split()))[1:]
    best = cur = a[0]
    for x in a[1:]:
        cur = x if cur + x < x else cur + x
        if cur > best: best = cur
    print(best)
if __name__ == '__main__':
    main()
