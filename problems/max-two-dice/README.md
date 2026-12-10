[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/max-two-dice)

# Expected larger face

**Medium** · Probability · Jane Street-style

Two fair dice are rolled. What is the expected value of the larger face (if they tie, that face)?

## Offline coding version

Read `sides` from standard input (number of faces per fair die; sum k*(2k-1)/sides² over k=1..sides). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
6
```

**Output**

```text
4.472222222222222
```

<details><summary>Solution notes</summary>

Enumerate the 36 pairs or sum the survival function. The expectation is 161/36.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py max-two-dice
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
