import sys
from collections import deque
def main():
    lines = [ln for ln in sys.stdin.read().splitlines() if ln.strip()]
    n = int(lines[0])
    q = deque()
    for line in lines[1:1+n]:
        p = line.split()
        if p[0] == "ADD":
            q.append([int(p[1]), int(p[2])])
        elif p[0] == "CXL":
            oid = int(p[1])
            q = deque(o for o in q if o[0] != oid)
        else:
            qty = int(p[1])
            while qty > 0 and q:
                take = min(qty, q[0][1])
                q[0][1] -= take
                qty -= take
                if q[0][1] == 0:
                    q.popleft()
    if not q:
        print("EMPTY")
    else:
        print("\n".join(f"{o[0]} {o[1]}" for o in q))
if __name__ == "__main__":
    main()
