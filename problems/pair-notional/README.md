[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/pair-notional)

# Two clips that sum to a target

**Easy** · Coding · Citadel-style

You need two earlier prints whose prices sum to a target notional. Prices are not necessarily unique. Print the smallest index i, then the smallest index j > i, of a pair that sums to the target (0-based). If none exists, print `-1 -1`.

Input: n, target, then n prices. Output: two integers.

2 ≤ n ≤ 100000 · prices fit in a signed 32-bit integer

## Worked example

**Input**

```text
5 9
2 7 11 15 2
```

**Output**

```text
0 1
```

<details><summary>Solution notes</summary>

Scan left to right. Before recording the current price, check whether its complement was seen. Recording only the first index of each price yields the smallest valid i, then the smallest j for that i.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py pair-notional
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
