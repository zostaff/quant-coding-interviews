import sys
from collections import OrderedDict
def main():
    lines = [ln for ln in sys.stdin.read().splitlines() if ln.strip()]
    cap, n = map(int, lines[0].split())
    od = OrderedDict()
    out = []
    for line in lines[1:1+n]:
        p = line.split()
        if p[0] == "PUT":
            k, v = int(p[1]), int(p[2])
            if k in od:
                od.move_to_end(k)
                od[k] = v
            else:
                if len(od) == cap:
                    od.popitem(last=False)
                od[k] = v
        else:
            k = int(p[1])
            if k not in od:
                out.append("-1")
            else:
                od.move_to_end(k)
                out.append(str(od[k]))
    print("\n".join(out))
if __name__ == "__main__":
    main()
