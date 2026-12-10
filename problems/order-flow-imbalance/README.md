# Order-flow imbalance

Easy · coding · HRT-style

Trades are signed: +1 is a buyer-initiated print, −1 is seller-initiated, followed by a positive size. Let B be aggressive buy size and S be aggressive sell size. Print two integers: the net B−S, then the imbalance in basis points

10000 · (B−S) / (B+S)

truncated toward zero. If B+S is 0, the second number is 0.

Input: n, then n lines of `sign size`. Output: two integers.

1 ≤ n ≤ 100000 · sign is −1 or 1

## Example

Input

```text
4
1 10
-1 4
1 6
-1 2
```

Output

```text
10 4545
```

<details><summary>Solution notes</summary>

Sum sizes on each side of the tape. The first output is the net. The second is the net scaled by 10000 and divided by the gross, truncated toward zero.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/order-flow-imbalance)
