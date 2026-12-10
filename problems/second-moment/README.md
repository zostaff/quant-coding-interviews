[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/second-moment)

# Rolling second moment

**Medium** · Coding · Citadel-style

A z-score needs a mean and a second moment. For each window of width w, print the exact integer

w · Σ x² − (Σ x)²

which is w² times the population variance of that window. Keep both the sum and the sum of squares online so the whole series is linear in n.

Input: n, w, then n integers. Output: n−w+1 integers on one line.

1 ≤ w ≤ n ≤ 100000 · values are small enough that the moment fits in a signed 64-bit integer

## Worked example

**Input**

```text
5 3
1 2 3 4 5
```

**Output**

```text
6 6 6
```

<details><summary>Solution notes</summary>

Let S be the window sum and Q the sum of squares. The printed value is w·Q − S². When the window slides, subtract the outgoing sample from both accumulators and add the incoming one.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py second-moment
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
