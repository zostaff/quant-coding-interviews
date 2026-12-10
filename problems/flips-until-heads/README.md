# Expected flips until the first heads

Easy · probability · Jane Street-style

A fair coin is flipped until the first heads. What is the expected number of flips, including the successful one?

## Offline coding version

Read `p` from standard input (positive probability of heads per flip). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Example

Input

```text
0.5
```

Output

```text
2
```

<details><summary>Solution notes</summary>

E = 1 + (1/2)·0 + (1/2)·E, so E = 2.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/flips-until-heads)
