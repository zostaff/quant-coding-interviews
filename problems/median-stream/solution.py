import heapq, sys
def main():
    a = list(map(int, sys.stdin.read().split()))[1:]
    lo, hi, out = [], [], []
    for x in a:
        if not lo or x <= -lo[0]:
            heapq.heappush(lo, -x)
        else:
            heapq.heappush(hi, x)
        if len(lo) < len(hi):
            heapq.heappush(lo, -heapq.heappop(hi))
        elif len(lo) > len(hi) + 1:
            heapq.heappush(hi, -heapq.heappop(lo))
        out.append(str(-lo[0]))
    print(" ".join(out))
if __name__ == "__main__":
    main()
