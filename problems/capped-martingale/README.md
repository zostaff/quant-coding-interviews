[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/capped-martingale)

# A martingale stopped after three losses

**Medium** · Probability · Jane Street-style

You bet 1 on a fair coin and stop when you win. After a loss you double the stake. You also stop, and eat the loss, if you lose three times in a row. Each winning bet pays 1:1. What is your expected profit?

## Offline coding version

Read `p cap` from standard input (win probability, integer cap from 1 to 30; unit initial stake). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
0.5 3
```

**Output**

```text
0
```

<details><summary>Solution notes</summary>

P(+1) = 7/8 and P(−7) = 1/8. The expectation is zero. The cap does not create an edge on a fair coin; it only changes the shape of the distribution.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py capped-martingale
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
