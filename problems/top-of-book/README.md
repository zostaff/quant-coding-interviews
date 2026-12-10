# Best bid and offer after each update

Easy · coding · HRT-style

A top-of-book feed sends level updates, not full depth. Each update is `B price qty` or `S price qty` and replaces that price level. Quantity 0 deletes the level. After every update, print the best bid price and the best offer price, or 0 when that side is empty. Best bid is the highest bid price. Best offer is the lowest offer price.

Input: n, then n updates. Output: n lines of `bid offer`.

1 ≤ n ≤ 100000 · prices are positive

## Example

Input

```text
4
B 100 5
S 102 4
B 101 1
S 102 0
```

Output

```text
100 0
100 102
101 102
101 0
```

<details><summary>Solution notes</summary>

Two ordered maps. An update overwrites or erases one key. The answer after each update is the maximum remaining bid and the minimum remaining offer.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/top-of-book)
