[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/volume-bars)

# Volume-clock bars

**Easy** · Coding · HRT-style

Build volume bars. A bar closes when cumulative size reaches a threshold, and the next print starts a new bar. Print how many prints landed in each closed bar. A trailing partial bar that never reaches the threshold is dropped.

Input: threshold, n, then n positive sizes. Output: one integer per closed bar, or a blank line if none close.

threshold ≥ 1 · 1 ≤ n ≤ 100000

## Worked example

**Input**

```text
10 6
3 3 4 8 1 1
```

**Output**

```text
3 3
```

<details><summary>Solution notes</summary>

One pass. A bar's length is the number of prints it absorbed. Close it as soon as the sum is at least the threshold, even if a single print overshoots.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py volume-bars
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
