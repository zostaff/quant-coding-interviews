[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/two-tickets)

# At least one winning ticket

**Medium** · Probability · Jane Street-style

You bought two tickets. Each wins or loses independently with equal probability, and you are told that at least one of them won. What is the probability that both won?

## Offline coding version

Read `p` from standard input (independent ticket win probability, 0 < p <= 1). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
0.5
```

**Output**

```text
0.3333333333333333
```

<details><summary>Solution notes</summary>

The conditional sample space is {win/win, win/lose, lose/win}, so the probability both won is 1/3.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py two-tickets
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
