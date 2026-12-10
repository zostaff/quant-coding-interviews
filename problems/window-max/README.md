[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/window-max)

# Rolling maximum of a quote

**Medium** · Coding · Citadel-style

For every window of w consecutive quotes, print the maximum. Windows overlap and move by one quote.

Input: n, w, then n quotes. Output: n−w+1 integers on one line.

1 ≤ w ≤ n ≤ 100000

## Worked example

**Input**

```text
8 3
1 3 2 5 4 4 1 6
```

**Output**

```text
3 5 5 5 4 6
```

<details><summary>Solution notes</summary>

Maintain a deque of candidate indices in decreasing quote order. Before pushing the new index, pop the back while it is smaller or equal. Pop the front when its index is older than i−w+1.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py window-max
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
