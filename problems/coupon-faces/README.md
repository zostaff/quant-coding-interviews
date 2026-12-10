# Expected rolls to see every face

Hard · probability · Jane Street-style

You roll a fair die until every face has appeared at least once. What is the expected number of rolls?

## Offline coding version

Read `sides` from standard input (integer number of equally likely faces, 1..100000). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Example

Input

```text
6
```

Output

```text
14.7
```

<details><summary>Solution notes</summary>

E = 6·(1 + 1/2 + 1/3 + 1/4 + 1/5 + 1/6) = 14.7.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/coupon-faces)
