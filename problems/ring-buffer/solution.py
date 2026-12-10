import sys
def main():
    lines = [ln for ln in sys.stdin.read().splitlines() if ln.strip()]
    cap, n = map(int, lines[0].split())
    buf = [0] * cap
    head = tail = size = 0
    out = []
    for line in lines[1:1+n]:
        p = line.split()
        if p[0] == "PUSH":
            if size == cap:
                out.append("FULL")
            else:
                buf[tail] = int(p[1])
                tail = (tail + 1) % cap
                size += 1
                out.append("OK")
        else:
            if size == 0:
                out.append("EMPTY")
            else:
                out.append(str(buf[head]))
                head = (head + 1) % cap
                size -= 1
    print("\n".join(out))
if __name__ == "__main__":
    main()
