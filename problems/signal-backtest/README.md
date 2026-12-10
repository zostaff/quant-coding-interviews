[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/signal-backtest)

# Lagged signal backtest

**Easy** · Coding · Citadel-style

A toy vectorized backtest. You are given a position signal in {−1, 0, 1} decided at each bar, and the simple return of the next bar is what that position earns. The position at bar i earns the return at bar i+1. The last signal earns nothing, because there is no following return. Sum the products.

Input: n, then n signals, then n returns. Output: one integer.

2 ≤ n ≤ 100000

## Worked example

**Input**

```text
4
1 0 -1 1
2 3 -4 5
```

**Output**

```text
-2
```

<details><summary>Solution notes</summary>

PnL = Σ signal[i] · return[i+1] for i from 0 to n−2. That is the whole model: no costs, no sizing, just the lag.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py signal-backtest
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
