[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/kelly-bps)

# Kelly fraction in basis points

**Medium** · Coding · Citadel-style

A bet pays net odds b: if you stake 1 and win, profit is b; if you lose, you lose the stake. The win probability is p. The Kelly fraction of bankroll is f = p − (1−p)/b, clamped to [0, 1].

p and b are given in basis points (10000 means 1.0). Print f in basis points, truncated toward zero, then clamped into 0…10000.

Input: one line, `p_bps b_bps`. Output: one integer.

0 ≤ p_bps ≤ 10000 · 1 ≤ b_bps ≤ 1e6

## Worked example

**Input**

```text
6000 10000
```

**Output**

```text
2000
```

<details><summary>Solution notes</summary>

Substitute p = p_bps/10000 and b = b_bps/10000 into f = p − (1−p)/b and clear the denominator. Clamp at zero when the edge is negative, and at 10000 so the fraction never exceeds the whole bankroll.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py kelly-bps
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
