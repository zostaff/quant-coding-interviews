# Factor PnL attribution

Easy · coding · Citadel-style

A book's daily PnL is explained as the dot product of factor exposures and factor returns, both integers. Print that sum. Residual is out of scope.

Input: k, then k exposures, then k factor returns. Output: one integer.

1 ≤ k ≤ 1000

## Example

Input

```text
3
2 -1 4
5 3 1
```

Output

```text
11
```

<details><summary>Solution notes</summary>

PnL = Σ exposure[i] · return[i]. Nothing is lagged and nothing is residualized.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/factor-pnl)
