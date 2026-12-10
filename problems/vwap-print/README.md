[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/vwap-print)

# Volume-weighted average print

**Easy** · Coding · Citadel-style

A child order prints at integer prices with integer sizes. The VWAP is the size-weighted average price. Because the rest of this desk speaks integers, print the VWAP truncated toward zero (the integer division of notional by total size).

Input: n, then n lines of `price size`. Output: one integer. Total size is at least 1.

1 ≤ n ≤ 100000 · 1 ≤ price, size ≤ 1e6

## Worked example

**Input**

```text
3
100 2
101 1
99 1
```

**Output**

```text
100
```

<details><summary>Solution notes</summary>

Accumulate price×size and size in 64-bit integers, then divide. Truncation toward zero is ordinary integer division for positive numbers.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py vwap-print
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
