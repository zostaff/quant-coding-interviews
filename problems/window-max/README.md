# Rolling maximum of a quote

Medium · coding · Citadel-style

For every window of w consecutive quotes, print the maximum. Windows overlap and move by one quote.

Input: n, w, then n quotes. Output: n−w+1 integers on one line.

1 ≤ w ≤ n ≤ 100000

## Example

Input

```text
8 3
1 3 2 5 4 4 1 6
```

Output

```text
3 5 5 5 4 6
```

<details><summary>Solution notes</summary>

Maintain a deque of candidate indices in decreasing quote order. Before pushing the new index, pop the back while it is smaller or equal. Pop the front when its index is older than i−w+1.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/window-max)
