[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/queue-position)

# FIFO queue at one price

**Medium** · Coding · HRT-style

One price level, first-in first-out. Commands:

`ADD id qty` joins the back.
`CXL id` removes that order wherever it stands. Unknown ids do nothing.
`EXEC qty` fills from the front, possibly across several orders, and shrinks or removes them.

After all commands, print the remaining orders from front to back as `id qty`, one per line. If the level is empty, print `EMPTY`.

Input: n, then n commands.

1 ≤ n ≤ 5000 · quantities are positive

## Worked example

**Input**

```text
5
ADD 1 5
ADD 2 4
EXEC 3
CXL 2
ADD 3 1
```

**Output**

```text
1 2
3 1
```

<details><summary>Solution notes</summary>

Store the level as a queue. Executions only touch the front. Cancels scan for the id. What is left, in order, is the queue position a new order would stand behind.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py queue-position
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
