[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/at-least-one-six)

# At least one six in four rolls

**Easy** · Probability · Jane Street-style

You roll a fair die four times. What is the probability of seeing at least one six?

## Offline coding version

Read `p rolls` from standard input (probability of a hit on each independent roll; nonnegative integer roll count). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
0.16666666666666666 4
```

**Output**

```text
0.5177469135802469
```

<details><summary>Solution notes</summary>

P(no six) = (5/6)^4. Subtract from 1.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py at-least-one-six
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
