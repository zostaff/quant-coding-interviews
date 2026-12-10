import sys
def main():
    a = list(map(int, sys.stdin.read().split()))[1:]
    best = 0
    cheap = a[0]
    for x in a[1:]:
        if x - cheap > best: best = x - cheap
        if x < cheap: cheap = x
    print(best)
if __name__ == '__main__':
    main()
