[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/fix-like)

# Read a FIX-like order line

**Easy** · Coding · HRT-style

A toy order gateway sends one message per line. Fields are separated by `|` and look like `tag=value`. You care about five tags, printed in this order: 35 (message type), 55 (symbol), 54 (side), 38 (quantity), 44 (price). A missing tag prints `-`. Ignore any other tags. Values contain no spaces or pipes.

Input: n, then n message lines. Output: n lines of five fields.

1 ≤ n ≤ 1000 · each line is shorter than 500 characters

## Worked example

**Input**

```text
2
35=D|55=AAPL|54=1|38=100|44=15025
55=MSFT|38=5
```

**Output**

```text
D AAPL 1 100 15025
- MSFT - 5 -
```

<details><summary>Solution notes</summary>

Parse each line into a map from tag to value. Read the five tags you were asked for and substitute a dash when the key is absent.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py fix-like
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
