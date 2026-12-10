[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/binomial-call)

# Integer binomial call

**Hard** · Coding · Jane Street-style

Price a call on a tiny recombining tree with integer moves. The spot starts at S. Over n steps, each up move adds u and each down move subtracts d. There are C(n, k) paths with k up moves. The risk-neutral probability of up, in tenths, is p (an integer from 0 to 10), so a path with k ups has weight C(n, k) · p^k · (10−p)^(n−k). The call payoff of that path is max(S + k·u − (n−k)·d − K, 0).

Print the probability-weighted average payoff, rounded to the nearest integer (halves round away from zero, which is upward here because payoffs are ≥ 0). The denominator is 10^n.

Input: one line, `S K n u d p`. Output: one integer. n is at most 12.

0 ≤ n ≤ 12 · 0 ≤ p ≤ 10 · u, d, S, K are non-negative integers

## Worked example

**Input**

```text
100 100 2 10 10 5
```

**Output**

```text
5
```

<details><summary>Solution notes</summary>

Group paths by the up-count k. The weight of k is the binomial probability times 10^n, which is an integer. Sum payoff(k)·weight(k), add half the denominator, and divide.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py binomial-call
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
