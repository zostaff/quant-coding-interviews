[← Problem index](../../README.md#problem-index) · [Practice online](https://quantleak.zip/practice/limit-book)

# Add, cancel, and match a small book

**Hard** · Coding · HRT-style

Run a price-time limit book. Each command is either

`ADD id B|S price qty`

or

`CXL id`.

Bids rest at their price, best bid is the highest price. Offers rest at their price, best offer is the lowest price. Time priority is the order commands were accepted. An incoming bid matches resting offers at prices less than or equal to its limit, walking from the best offer outward, and trades at the resting price. An incoming offer matches resting bids at prices greater than or equal to its limit, at the resting bid price. A partial remainder rests. A cancel removes a resting order and does nothing if the id is unknown or already filled. Ids are unique among live orders.

Print one line per trade as `qty price`, in the order trades happened. After all commands, print the final best bid as `BID price qty` (qty is the total still resting at that best price) or `BID 0 0` if the bid book is empty, and the same for `ASK`.

Input: n, then n commands. Output: the trades and the two book lines.

1 ≤ n ≤ 2000 · prices and quantities are positive integers · ids are positive integers

## Worked example

**Input**

```text
3
ADD 1 S 101 5
ADD 2 B 100 10
ADD 3 B 101 4
```

**Output**

```text
4 101
BID 100 10
ASK 101 1
```

<details><summary>Solution notes</summary>

Keep each price level as a FIFO queue, bids in a structure ordered high to low and offers low to high. An aggressive order walks the opposite side until its quantity is gone or the next price does not cross. What is left joins the back of its own level.

</details>

## Run this exercise

From the repository root:

```sh
python3 check.py limit-book
```

[Python](solution.py) · [C++](solution.cpp) · [Rust](solution.rs) · [Test cases](tests.json)
