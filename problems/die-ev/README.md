[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/die-ev)

# Expected face of a fair die

**Easy** · Probability · Jane Street-style

A fair six-sided die is rolled once. What is the expected face value?

## Offline coding version

Read `sides` from standard input (fair die with faces 1 through sides). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
6
```

**Output**

```text
3.5
```

<details><summary>Solution notes</summary>

E = (1+2+3+4+5+6)/6 = 3.5.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py die-ev
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
