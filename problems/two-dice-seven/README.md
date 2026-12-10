[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/two-dice-seven)

# Chance two dice sum to 7

**Easy** · Probability · Jane Street-style

Two fair dice are rolled. What is the probability that the faces sum to 7?

## Offline coding version

Read `sides target` from standard input (two fair dice; integer target between 2 and 2*sides). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
6 7
```

**Output**

```text
0.16666666666666666
```

<details><summary>Solution notes</summary>

Six of the 36 ordered outcomes sum to 7, so the probability is 1/6.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py two-dice-seven
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
