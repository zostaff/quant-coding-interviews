[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/two-cuts)

# Two random cuts and a triangle

**Hard** · Probability · Jane Street-style

A stick is broken by choosing two cut points independently and uniformly along its length. What is the probability that the three pieces can form a triangle?

## Offline coding version

Read `limit` from standard input (maximum allowed piece as fraction of stick, from 1/3 to 1/2; inclusion-exclusion on the three spacings). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
0.5
```

**Output**

```text
0.25
```

<details><summary>Solution notes</summary>

Order the cuts. Each piece is less than half the stick on a set of area 1/4. The probability is 1/4.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py two-cuts
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
