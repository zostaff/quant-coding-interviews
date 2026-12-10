[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/corr-milli)

# Correlation in milli-units

**Medium** · Coding · Citadel-style

Two aligned integer series x and y have the same length n. Their population correlation, scaled by 1000 and truncated toward zero, is

1000 · (n·Σxy − Σx·Σy) / isqrt( (n·Σx² − (Σx)²) · (n·Σy² − (Σy)²) )

If either variance numerator is ≤ 0, print 0.

Input: n, then n values of x, then n values of y. Output: one integer.

2 ≤ n ≤ 100000 · products fit in a signed 64-bit integer

## Worked example

**Input**

```text
4
1 2 3 4
1 2 3 5
```

**Output**

```text
1000
```

<details><summary>Solution notes</summary>

Compute five accumulators: Σx, Σy, Σx², Σy², Σxy. Plug them into the integer formula and divide toward zero.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py corr-milli
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
