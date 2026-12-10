# Inventory PnL from mids

Easy · coding · Citadel-style

You hold an integer inventory at the start of each interval, and the mid moves from one print to the next. Inventory at print i earns (mid[i+1] − mid[i]). Sum that over the path. The last inventory is marked but has no following mid, so it earns nothing.

Input: n, then n inventories, then n mids. Output: one integer.

2 ≤ n ≤ 100000

## Example

Input

```text
4
1 1 -2 0
10 11 11 9
```

Output

```text
5
```

<details><summary>Solution notes</summary>

PnL = Σ inventory[i] · (mid[i+1] − mid[i]). This is the discrete mark-to-market of a position you already held.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/inventory-pnl)
