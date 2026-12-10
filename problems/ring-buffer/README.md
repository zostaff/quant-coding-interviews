[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/ring-buffer)

# Fixed ring of market events

**Easy** · Coding · HRT-style

A single-producer ring holds `cap` integers. `PUSH x` writes the next slot and prints `OK`, or prints `FULL` and writes nothing when every slot is occupied. `POP` prints the oldest value and frees that slot, or prints `EMPTY`.

This is the sequential version of the ring a feed handler uses. You do not have to insert atomics. The occupancy rules are the ones a correct lock-free ring still has to obey.

Input: cap, n, then n commands. Output: one line per command.

1 ≤ cap ≤ 1000 · 1 ≤ n ≤ 5000

## Worked example

**Input**

```text
2 6
PUSH 1
PUSH 2
PUSH 3
POP
PUSH 4
POP
```

**Output**

```text
OK
OK
FULL
1
OK
2
```

<details><summary>Solution notes</summary>

A circular buffer plus an explicit size distinguishes empty from full. Tail advances on a successful push, head on a successful pop, both modulo the capacity.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py ring-buffer
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
