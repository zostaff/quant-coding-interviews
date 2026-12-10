[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/bayes-screen)

# A rare flag and a noisy screen

**Medium** · Probability · Jane Street-style

One percent of names on a list are flagged. A screen catches 99% of flagged names and also raises a false alarm on 1% of clean names. A name just screened positive. What is the probability it is truly flagged?

## Offline coding version

Read `prior sensitivity false_positive` from standard input (prior probability of a flagged name, sensitivity and false positive rate; positive evidence probability). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
0.01 0.99 0.01
```

**Output**

```text
0.5
```

<details><summary>Solution notes</summary>

P(flag and positive) = 0.01·0.99. P(clean and positive) = 0.99·0.01. The posterior is 1/2.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py bayes-screen
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
