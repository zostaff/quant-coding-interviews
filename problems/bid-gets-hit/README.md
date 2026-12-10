[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/bid-gets-hit)

# You get filled when you are wrong

**Hard** · Probability · Jane Street-style

The true value is 1, 2, or 3, equally likely, and you do not see it. You bid 2 to buy one unit. The seller knows the value and sells to you only when the value is less than or equal to your bid. Conditional on being filled, what is your expected profit (value minus the price you paid)?

## Offline coding version

Read `bid` from standard input (integer bid within the support of a uniform fair value on 1..N; fills occur at values <= bid). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Worked example

**Input**

```text
2
```

**Output**

```text
-0.5
```

<details><summary>Solution notes</summary>

Fills happen on {1, 2}. E[value | fill] = 1.5. Profit = 1.5 − 2 = −0.5. The missing high value is the adverse selection.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py bid-gets-hit
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
