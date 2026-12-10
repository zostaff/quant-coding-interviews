[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/factor-pnl)

# Factor PnL attribution

**Easy** · Coding · Citadel-style

A book's daily PnL is explained as the dot product of factor exposures and factor returns, both integers. Print that sum. Residual is out of scope.

Input: k, then k exposures, then k factor returns. Output: one integer.

1 ≤ k ≤ 1000

## Worked example

**Input**

```text
3
2 -1 4
5 3 1
```

**Output**

```text
11
```

<details><summary>Solution notes</summary>

PnL = Σ exposure[i] · return[i]. Nothing is lagged and nothing is residualized.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py factor-pnl
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
