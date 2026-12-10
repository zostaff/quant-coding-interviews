# Sharpe in milli-units

Medium · coding · Citadel-style

Daily simple returns are integers (a return of 5 means five units, not five percent). The risk-free rate is 0. Using the population standard deviation, the Sharpe ratio is mean / stdev. Print it scaled by 1000 and truncated toward zero:

1000 · (Σ r) / isqrt(n · Σ r² − (Σ r)²)

If the variance numerator is 0, print 0. isqrt is the integer square root (floor).

Input: n, then n returns (may be negative). Output: one integer.

2 ≤ n ≤ 100000 · returns fit so the variance numerator fits in a signed 64-bit integer

## Example

Input

```text
5
1 2 -1 3 0
```

Output

```text
714
```

<details><summary>Solution notes</summary>

Compute the sum and the sum of squares. The printed Sharpe is a toward-zero division of 1000·sum by the integer square root of the population-variance numerator. A flat series prints 0.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/sharpe-milli)
