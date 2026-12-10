[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/maker-spread)

# A one-lot spread that sometimes fills

**Hard** · Probability · Jane Street-style

You post a bid at 99 and an offer at 101 around a mid of 100. Over the next instant, exactly one of three things happens, with equal probability: a seller hits your bid, a buyer lifts your offer, or nothing trades and both quotes expire. If you buy, the later mid you mark against is 98. If you sell, the later mid is 102. If nothing trades, your profit is 0. What is your expected profit on the round?

## Offline coding version

Read `bid ask buy_mark sell_mark` from standard input (bid, offer, and conditional marks; buy, sell and no fill equiprobable). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
99 101 98 102
```

**Output**

```text
-0.6666666666666666
```

<details><summary>Solution notes</summary>

The three outcomes pay −1, −1, and 0. The expectation is −2/3. The spread looks like 2 points of edge and the marks take more than that back.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py maker-spread
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
