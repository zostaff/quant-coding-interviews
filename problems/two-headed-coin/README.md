[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/two-headed-coin)

# Fair coin or two-headed coin

**Medium** · Probability · Jane Street-style

A drawer has two coins. One is fair, one has heads on both sides. You pick one at random, flip it once, and see heads. What is the probability you are holding the two-headed coin?

## Offline coding version

Read `prior` from standard input (prior probability of the two-headed coin; other coin fair). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
0.5
```

**Output**

```text
0.6666666666666666
```

<details><summary>Solution notes</summary>

P(H | two-headed) = 1, P(H | fair) = 1/2, equal priors. Posterior of the two-headed coin is 2/3.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py two-headed-coin
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
