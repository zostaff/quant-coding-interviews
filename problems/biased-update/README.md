[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/biased-update)

# Two hypotheses, two flips

**Medium** · Probability · Jane Street-style

A coin is either fair or has heads probability 0.8, with equal prior probability. You observe heads then tails, in that order. What is the posterior probability that the coin is the biased one?

## Offline coding version

Read `p` from standard input (heads probability of biased coin; equal priors, observations H then T). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
0.8
```

**Output**

```text
0.3902439024390244
```

<details><summary>Solution notes</summary>

Likelihoods 0.16 and 0.25. Posterior of the biased coin is 0.16 / 0.41.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py biased-update
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
