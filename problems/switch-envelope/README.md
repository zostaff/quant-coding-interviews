# Two of three envelopes

Medium · probability · Jane Street-style

Three sealed envelopes are shuffled. Exactly one holds a bonus. You pick one and do not open it. The host, who knows the contents, opens a different empty envelope. You may stick or switch to the remaining closed envelope. What is the probability of getting the bonus if you switch?

## Offline coding version

Read `count` from standard input (integer envelope count >= 3; host opens all but the original choice and one alternative). Print one number. The first example reproduces a round of the original exercise.

Give a decimal. Fractions are welcome if you convert them.

## Example

Input

```text
3
```

Output

```text
0.6666666666666666
```

<details><summary>Solution notes</summary>

Switching wins with probability 2/3. Sticking wins with probability 1/3. The host's reveal concentrates the other 2/3 on the remaining envelope.

</details>

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Practice online](https://quantleak.zip/practice/switch-envelope)
