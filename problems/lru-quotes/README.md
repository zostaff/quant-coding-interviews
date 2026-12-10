[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/lru-quotes)

# LRU cache of last quotes

**Medium** · Coding · HRT-style

A gateway keeps the last `cap` quote keys. Commands are `PUT key value` and `GET key`. A PUT of an existing key refreshes it and replaces the value. A PUT of a new key drops the least recently used key when the cache is full. GET prints the value, or -1 if the key is absent, and also counts as a use.

Input: cap, n, then n commands. Output: one integer per GET, each on its own line.

1 ≤ cap ≤ 1000 · 1 ≤ n ≤ 5000 · keys and values are integers

## Worked example

**Input**

```text
2 6
PUT 1 10
PUT 2 20
GET 1
PUT 3 30
GET 2
GET 3
```

**Output**

```text
10
-1
30
```

<details><summary>Solution notes</summary>

An ordered map from oldest to newest does the job. Move a key to the newest end on every hit. Evict the oldest end only when a brand new key would exceed the cap.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py lru-quotes
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
