[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/qty-pnl)

# PnL from a size and a price change

**Easy** · Mental math · Jane Street-style

You have 60 seconds. Answer as many as you can. A wrong answer costs the point and the clock keeps running. The round is solved once your correct count reaches the mark for this drill. Your best correct count on this browser is kept.

## Offline coding version

Read `quantity move` from standard input (signed profit for a long position). Print one number. The first example reproduces a round of the original exercise.

60 seconds · integer answers

## Worked example

**Input**

```text
25 -2
```

**Output**

```text
-50
```

<details><summary>Solution notes</summary>

These are the same operations a junior is asked to do while a senior watches the clock: products, percents, mids, and basis points. Speed comes from keeping the intermediate number small, not from a new formula.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py qty-pnl
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
