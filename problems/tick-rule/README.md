[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/tick-rule)

# Tick-rule sign sum

**Easy** · Coding · HRT-style

When a tape has no aggressor flag, the tick rule signs each price change: +1 if the price rose, −1 if it fell, 0 if it was unchanged. The first print has no sign. Print the sum of the signs.

Input: n, then n prices. Output: one integer.

2 ≤ n ≤ 100000

## Worked example

**Input**

```text
6
10 11 11 9 9 12
```

**Output**

```text
1
```

<details><summary>Solution notes</summary>

Walk consecutive pairs. Add the sign of the difference. This is the plain tick rule without the zero-tick carry used in some tape classifiers.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py tick-rule
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
