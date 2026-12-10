[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/fair-ruin)

# Fair gambler's absorption

**Medium** · Probability · Jane Street-style

A fair game: each step you win or lose 1 with equal probability. You start with 3 and stop at 0 or at 10. What is the probability you hit 0 before 10?

## Offline coding version

Read `start cap` from standard input (initial fortune and positive absorbing upper boundary). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
3 10
```

**Output**

```text
0.7
```

<details><summary>Solution notes</summary>

For a fair random walk, the probability of hitting 0 before N from i is (N−i)/N. Here that is 7/10.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py fair-ruin
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
