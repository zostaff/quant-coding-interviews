# Sortino against a zero target

Medium · coding · Citadel-style

Same integer returns as the Sharpe drill, but the denominator only punishes losses. Let D be the sum of squares of the strictly negative returns (zeros and gains contribute nothing). Print

1000 · (Σ r) / isqrt(n · D)

truncated toward zero. If D is 0, print 0. isqrt is the floor square root.

Input: n, then n returns. Output: one integer.

2 ≤ n ≤ 100000

## Example

Input

```text
5
1 2 -1 3 0
```

Output

```text
2500
```

<details><summary>Solution notes</summary>

Downside deviation here is the root-mean-square of the negative part, with the mean taken over every day. The algebra collapses to sum(r) / sqrt(n·D).

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/sortino-milli)
