[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/window-mean)

# Rolling integer mean

**Easy** · Coding · Citadel-style

Same sliding window as a rolling sum, but print the mean of each window truncated toward zero.

Input: n, w, then n integers. Output: n−w+1 integers on one line.

1 ≤ w ≤ n ≤ 100000

## Worked example

**Input**

```text
6 3
1 2 3 4 5 6
```

**Output**

```text
2 3 4 5
```

<details><summary>Solution notes</summary>

Maintain the window sum, then divide by w with toward-zero division. In Python, use integer division that matches C++ for negatives: truncate toward zero, not floor.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py window-mean
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
