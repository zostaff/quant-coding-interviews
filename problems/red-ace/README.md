[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/red-ace)

# An ace, given that the card is red

**Easy** · Probability · Jane Street-style

A standard 52-card deck is shuffled and one card is drawn. You are told it is red. What is the probability it is an ace?

## Offline coding version

Read `aces red_cards` from standard input (red aces and total red cards; red_cards > 0). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
2 26
```

**Output**

```text
0.07692307692307693
```

<details><summary>Solution notes</summary>

26 red cards, 2 of them aces. The conditional probability is 1/13.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py red-ace
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
