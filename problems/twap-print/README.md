# Time-weighted average print

Easy · coding · Citadel-style

A TWAP slice samples the mid at n evenly spaced times. Mids are positive integers. Print the average truncated toward zero.

Input: n, then n mids. Output: one integer.

1 ≤ n ≤ 100000 · 1 ≤ mid ≤ 1e9

## Example

Input

```text
4
10 12 11 15
```

Output

```text
12
```

<details><summary>Solution notes</summary>

Equal weights make TWAP the arithmetic mean. Truncate the integer division.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/twap-print)
