[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/reroll-once)

# One optional reroll

**Medium** · Probability · Jane Street-style

You roll a fair die. You may keep the face or discard it and take a fresh independent roll, which you must keep. You want to maximize the expected face. What expected face does the best policy achieve?

## Offline coding version

Read `sides` from standard input (number of sides on a fair die, integer 1..100000). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
6
```

**Output**

```text
4.25
```

<details><summary>Solution notes</summary>

Keep 4, 5, 6 and reroll the rest. Expectation = (4+5+6)/6 + (1/2)·3.5 = 4.25.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py reroll-once
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
