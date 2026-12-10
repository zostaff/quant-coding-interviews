# Rolling window sum

Easy · coding · HRT-style

A signal is an integer series. For a window of width w, print the sum of every contiguous block of w samples, from left to right. Do it with a running sum so each new window reuses the previous one.

Input: n, w, then n integers. Output: n−w+1 integers on one line.

1 ≤ w ≤ n ≤ 100000 · values fit in a signed 32-bit integer

## Example

Input

```text
6 3
1 2 3 4 5 6
```

Output

```text
6 9 12 15
```

<details><summary>Solution notes</summary>

Build the first window directly, then slide: add the incoming sample and subtract the one that left. Each sample is touched a constant number of times.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/window-sum)
