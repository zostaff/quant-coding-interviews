[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/pocket-pair)

# Matching ranks in two cards

**Easy** · Probability · Jane Street-style

Two cards are dealt from a standard 52-card deck. What is the probability they share a rank?

## Offline coding version

Read `ranks suits` from standard input (balanced deck with ranks*suits > 1). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
13 4
```

**Output**

```text
0.058823529411764705
```

<details><summary>Solution notes</summary>

Whatever the first card is, 3 of the other 51 cards pair it. The probability is 3/51 = 1/17.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py pocket-pair
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
