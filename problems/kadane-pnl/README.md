[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/kadane-pnl)

# Best contiguous PnL streak

**Medium** · Coding · Citadel-style

A strategy's bar PnL can be negative. Find the contiguous streak with the largest sum. The streak must contain at least one bar, so an all-negative week returns the least-bad bar.

Input: n, then n PnL integers. Output: one integer.

1 ≤ n ≤ 100000

## Worked example

**Input**

```text
8
-2 1 -3 4 -1 2 1 -5
```

**Output**

```text
6
```

<details><summary>Solution notes</summary>

Kadane's scan: best ending here is this bar plus the previous streak if that streak is positive. Track the maximum of those.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py kadane-pnl
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
