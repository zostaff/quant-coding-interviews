[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/wait-for-hh)

# Flips until heads-heads

**Hard** · Probability · Jane Street-style

A fair coin is flipped until two heads appear in a row. What is the expected number of flips?

## Offline coding version

Read `p` from standard input (positive probability of heads on each independent flip). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
0.5
```

**Output**

```text
6
```

<details><summary>Solution notes</summary>

Let E0 be the expectation with no progress and EH the expectation after a single heads. E0 = 1 + 0.5·EH + 0.5·E0 and EH = 1 + 0.5·0 + 0.5·E0. Solving gives E0 = 6.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py wait-for-hh
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
