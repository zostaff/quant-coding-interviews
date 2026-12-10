import sys
def main():
    lines = sys.stdin.read().splitlines()
    n = int(lines[0])
    want = ["35", "55", "54", "38", "44"]
    out = []
    for line in lines[1:1+n]:
        fields = {}
        for part in line.split("|"):
            if "=" in part:
                k, v = part.split("=", 1)
                fields[k] = v
        out.append(" ".join(fields.get(k, "-") for k in want))
    print("\n".join(out))
if __name__ == "__main__":
    main()
