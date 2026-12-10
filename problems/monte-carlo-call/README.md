[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/monte-carlo-call)

# Seeded Monte Carlo call

**Medium** · Coding · Jane Street-style

Price a call by a seeded random walk so two candidates get the same number. The generator is

state = (1664525 · state + 1013904223) mod 2^31

starting from `seed` masked to 31 bits (the high bit cleared). Each step draws one value and moves the spot by (draw mod 3) − 1, that is −1, 0, or +1. A path of `steps` moves starts at S. Its payoff is max(terminal − K, 0). Average N independent paths and truncate toward zero.

Input: `seed N steps S K`. Output: one integer. N and steps are small (at most a few hundred and a few dozen).

1 ≤ N ≤ 400 · 1 ≤ steps ≤ 40 · seed fits in a signed 64-bit integer

## Worked example

**Input**

```text
1 100 10 20 20
```

**Output**

```text
0
```

<details><summary>Solution notes</summary>

One linear congruential stream feeds every path in order. The discounted rate is zero in this drill: the answer is the plain average of terminal call payoffs, truncated toward zero.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py monte-carlo-call
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
