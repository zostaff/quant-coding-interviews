# One round-trip in a price path

Easy · coding · Citadel-style

You may buy one print and sell a later print of the same name. Prices are positive integers. The profit is the sale price minus the buy price. Return the best profit, or 0 if every later print is worse.

Input: n, then n prices. Output: one integer.

1 ≤ n ≤ 100000 · 1 ≤ price ≤ 1e9

## Example

Input

```text
6
7 1 5 3 6 4
```

Output

```text
5
```

<details><summary>Solution notes</summary>

Scan left to right. Keep the cheapest price already seen and the best sale-minus-that-cheap. Update the cheap price after considering the sale, so you never sell before you buy.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/best-trade)
