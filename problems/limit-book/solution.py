import sys
def main():
    lines = [ln for ln in sys.stdin.read().splitlines() if ln.strip()]
    n = int(lines[0])
    bids, asks, loc = {}, {}, {}
    trades = []
    def rest(side, oid, px, qty):
        if qty <= 0:
            return
        book = bids if side == "B" else asks
        book.setdefault(px, []).append([oid, qty])
        loc[oid] = (side, px)
    for line in lines[1:1+n]:
        p = line.split()
        if p[0] == "ADD":
            oid, side, px, qty = int(p[1]), p[2], int(p[3]), int(p[4])
            if side == "B":
                while qty > 0 and asks and min(asks) <= px:
                    ap = min(asks)
                    level = asks[ap]
                    while qty > 0 and level:
                        take = min(qty, level[0][1])
                        level[0][1] -= take
                        qty -= take
                        trades.append((take, ap))
                        if level[0][1] == 0:
                            loc.pop(level[0][0], None)
                            level.pop(0)
                    if not level:
                        del asks[ap]
                rest("B", oid, px, qty)
            else:
                while qty > 0 and bids and max(bids) >= px:
                    bp = max(bids)
                    level = bids[bp]
                    while qty > 0 and level:
                        take = min(qty, level[0][1])
                        level[0][1] -= take
                        qty -= take
                        trades.append((take, bp))
                        if level[0][1] == 0:
                            loc.pop(level[0][0], None)
                            level.pop(0)
                    if not level:
                        del bids[bp]
                rest("S", oid, px, qty)
        else:
            oid = int(p[1])
            if oid not in loc:
                continue
            side, px = loc.pop(oid)
            book = bids if side == "B" else asks
            book[px] = [o for o in book[px] if o[0] != oid]
            if not book[px]:
                del book[px]
    out = [f"{q} {px}" for q, px in trades]
    if bids:
        bp = max(bids)
        out.append(f"BID {bp} {sum(o[1] for o in bids[bp])}")
    else:
        out.append("BID 0 0")
    if asks:
        ap = min(asks)
        out.append(f"ASK {ap} {sum(o[1] for o in asks[ap])}")
    else:
        out.append("ASK 0 0")
    print("\n".join(out))
if __name__ == "__main__":
    main()
