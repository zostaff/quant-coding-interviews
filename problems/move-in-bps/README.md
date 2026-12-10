[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/move-in-bps)

# A price move in basis points

**Medium** · Mental math · Jane Street-style

You have 60 seconds. Answer as many as you can. A wrong answer costs the point and the clock keeps running. The round is solved once your correct count reaches the mark for this drill. Your best correct count on this browser is kept.

## Offline coding version

Read `price change` from standard input (signed price change in basis points of positive starting price). Print one number. The first example reproduces a round of the original exercise.

60 seconds · integer answers

## Worked example

**Input**

```text
125 1
```

**Output**

```text
80
```

<details><summary>Solution notes</summary>

These are the same operations a junior is asked to do while a senior watches the clock: products, percents, mids, and basis points. Speed comes from keeping the intermediate number small, not from a new formula.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py move-in-bps
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
