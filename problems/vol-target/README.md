[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/vol-target)

# Vol-targeted position

**Medium** · Coding · Citadel-style

A book targets a volatility of T (same units as the returns). Realized vol is the root-mean-square of the integer return sample: isqrt( (Σ r²) / n ), where the division inside is toward zero. The position, as a fraction of capital in basis points, is

10000 · T / realized

truncated toward zero. If realized vol is 0, print 0.

Input: T, n, then n returns. Output: one integer.

n ≥ 1 · T ≥ 0

## Worked example

**Input**

```text
10 4
1 -1 1 -1
```

**Output**

```text
100000
```

<details><summary>Solution notes</summary>

RMS uses the second moment only, not a demeaned variance. Divide the target by that RMS and scale by 10000.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py vol-target
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
