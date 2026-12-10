import sys
def main():
    a = list(map(int, sys.stdin.read().split()))[1:]
    s = 0
    for i in range(1, len(a)):
        if a[i] > a[i-1]: s += 1
        elif a[i] < a[i-1]: s -= 1
    print(s)
if __name__ == '__main__':
    main()
