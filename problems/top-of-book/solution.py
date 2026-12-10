import sys
def main():
    lines = [ln for ln in sys.stdin.read().splitlines() if ln.strip()]
    n = int(lines[0])
    bids, asks = {}, {}
    out = []
    for line in lines[1:1+n]:
        side, px, qty = line.split()
        px, qty = int(px), int(qty)
        book = bids if side == "B" else asks
        if qty == 0: book.pop(px, None)
        else: book[px] = qty
        b = max(bids) if bids else 0
        a = min(asks) if asks else 0
        out.append(f"{b} {a}")
    print("\n".join(out))
if __name__ == "__main__":
    main()
