[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/median-stream)

# Lower median of a print stream

**Hard** · Coding · HRT-style

Prints arrive one at a time. After each print, report the lower median of everything seen so far: the middle value when the count is odd, and the lower of the two middle values when the count is even. Stay in integers. No averaging.

Input: n, then n integers. Output: n medians on one line.

1 ≤ n ≤ 100000 · values fit in a signed 64-bit integer

## Worked example

**Input**

```text
5
1 5 2 4 3
```

**Output**

```text
1 1 2 2 3
```

<details><summary>Solution notes</summary>

Insert into the low half if the value is ≤ its top, otherwise into the high half, then rebalance so the low half has either the same number of items as the high half or one more.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py median-stream
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
