[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/max-drawdown)

# Peak-to-trough drawdown

**Easy** · Coding · Citadel-style

A desk marks a book to a sequence of positive integer prices. The drawdown at a print is the drop from the highest price seen so far (including that print) down to the current price. Return the largest drawdown. A path that never falls has drawdown 0.

Input: an integer n, then n prices. Output: one integer.

1 ≤ n ≤ 100000 · 1 ≤ price ≤ 1e9

## Worked example

**Input**

```text
5
100 120 90 130 80
```

**Output**

```text
50
```

<details><summary>Solution notes</summary>

Track the running maximum. The answer is the maximum of (peak − price) over the path, which is never negative.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py max-drawdown
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
