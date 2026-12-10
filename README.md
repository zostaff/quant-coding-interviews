# Quant Coding Interviews

![Quant Coding Interviews — 130 − 80 = 50](assets/drawdown.svg)

**English** · [简体中文](README.zh-CN.md) · [Practice online](https://quantleak.zip/practice)

Match a limit order, price a fill against an informed seller, or find the worst drawdown in a price path. Each of the 60 exercises includes Python, C++ and Rust solutions that run against the same fixtures.

[Worked examples](#four-problems-on-the-whiteboard) · [Preparation routes](#pick-a-preparation-route) · [All 60 exercises](#problem-index)

## Try one

| Exercise | Your challenge |
|---|---|
| [Maximum drawdown](problems/max-drawdown/) | Find the largest drop from a previous peak in a single pass. |
| [The informed seller](problems/bid-gets-hit/) | The seller knows the true value. What does a fill tell you about your bid? |
| [Limit order book](problems/limit-book/) | Match adds, cancels and partial fills in price–time order. |

## Run locally

The Python track needs Python 3.9+. To run all three languages, also install a C++17 compiler and rustc.

```sh
git clone https://github.com/zostaff/quant-coding-interviews.git
cd quant-coding-interviews
python3 check.py max-drawdown --lang python
```

Run `python3 check.py` for the full suite of 576 checks (192 cases × 3 languages).

## Four problems on the whiteboard

### 1. Find the worst drawdown

A desk marked its book at **100, 120, 90, 130, 80**. You can scan the tape once. Which peak and subsequent price produce the largest loss?

![Price, running peak and drawdown for all five marks](assets/running-peak.svg)

Keep two numbers: the highest mark seen so far and the largest drop from it. On the third print the drawdown is 30. A new peak resets the current drop to zero, then the final print takes it to **50**. An increasing path has zero drawdown. This takes O(n) time and O(1) auxiliary space.

[Read the exercise](problems/max-drawdown/) · [Inspect all four cases](problems/max-drawdown/tests.json)

### 2. Replay the queue

Two orders rest at the same price. An execution takes three units off the front. Does the unfilled part keep its place when a third order joins?

![Five successive states of the FIFO queue](assets/fifo-replay.svg)

Read left to right. Order 1 starts with five units and keeps its remaining two at the front. Cancelling order 2 leaves a single live order. The expected final output is two lines: `1 2` and `3 1`. For an interview follow-up, explain the cost of finding an arbitrary order to cancel in your chosen data structure.

[Run the FIFO exercise](problems/queue-position/) · [Extend it to a two-sided book](problems/limit-book/)

### 3. Price an informed fill

An asset is equally likely to be worth 1, 2 or 3. You bid 2. The seller knows its value and can decline. Before you look at the outcomes, estimate the expected profit **per fill**.

![Three possible values and the seller’s response to a bid of two](assets/adverse-selection.svg)

The unconditional mean value is 2. Conditional on a fill, the value is equally likely to be 1 or 2. You pay 2 for an asset worth 1.5 on average. If the interviewer instead asks for P&L **per quote**, include the no-trade state: (−1 + 0 + 0) / 3 = −1/3.

[Try the informed-seller problem](problems/bid-gets-hit/) · [Price a two-sided quote](problems/maker-spread/)

### 4. Convert a price move under pressure

A quote goes from 125 to 126. How many basis points did it move? Use the starting price for the denominator and keep the sign.

![Conversion of a one-point move into 80 basis points](assets/basis-points.svg)

Reverse the move as a mental check. From 126 back to 125 the change is approximately −79.37 bp, because the denominator changed. Run the signed examples offline or use the browser trainer for a timed round.

[See the fixtures](problems/move-in-bps/tests.json) · [Start the timed drill](https://quantleak.zip/practice/move-in-bps)

## Pick a preparation route

| Goal | Exercise sequence | Question to answer aloud |
|---|---|---|
| Quant research | [Drawdown](problems/max-drawdown/) → [Lagged signals](problems/signal-backtest/) → [Factor P&L](problems/factor-pnl/) | Which quantities were known before the return occurred? |
| Trading systems | [Ring buffer](problems/ring-buffer/) → [FIFO queue](problems/queue-position/) → [Limit book](problems/limit-book/) | What must remain true after a partial fill or cancellation? |
| Probability & trading | [Bayes screen](problems/bayes-screen/) → [Informed fill](problems/bid-gets-hit/) → [Maker spread](problems/maker-spread/) | Which observations change the probabilities of the remaining outcomes? |
| Desk arithmetic | [Quote midpoint](problems/mid-price/) → [Basis points](problems/move-in-bps/) → [Mixed drill](problems/desk-screen/) | What are the units, sign and rough magnitude before the exact calculation? |

## Work in your language

The checker accepts a problem directory name and an optional language. Start with one solution, open its fixtures, predict the output, then run it. C++ and Rust compile once per exercise in a temporary directory.

```sh
python3 check.py max-drawdown --lang python
python3 check.py queue-position --lang cpp
python3 check.py bid-gets-hit --lang rust
```

To feed your own tape directly to a solution:

```sh
printf '5\n100 120 90 130 80\n' | python3 problems/max-drawdown/solution.py
# 50
```

Each folder contains the statement, `solution.py`, `solution.cpp`, `solution.rs`, and `tests.json`. The checker compares output tokens for exact-answer tasks and uses the absolute tolerance specified in the fixture for numerical answers. Try adding a boundary case to your local copy before reading the editorial.

## Problem index

### Coding · 30 exercises

| Exercise | Difficulty | Practice style |
|---|---|---|
| [Peak-to-trough drawdown](problems/max-drawdown/) | Easy | Citadel |
| [One round-trip in a price path](problems/best-trade/) | Easy | Citadel |
| [Volume-weighted average print](problems/vwap-print/) | Easy | Citadel |
| [Time-weighted average print](problems/twap-print/) | Easy | Citadel |
| [Rolling window sum](problems/window-sum/) | Easy | HRT |
| [Rolling integer mean](problems/window-mean/) | Easy | Citadel |
| [Rolling second moment](problems/second-moment/) | Medium | Citadel |
| [Sharpe in milli-units](problems/sharpe-milli/) | Medium | Citadel |
| [Sortino against a zero target](problems/sortino-milli/) | Medium | Citadel |
| [Lagged signal backtest](problems/signal-backtest/) | Easy | Citadel |
| [Kelly fraction in basis points](problems/kelly-bps/) | Medium | Citadel |
| [Factor PnL attribution](problems/factor-pnl/) | Easy | Citadel |
| [Order-flow imbalance](problems/order-flow-imbalance/) | Easy | HRT |
| [Tick-rule sign sum](problems/tick-rule/) | Easy | HRT |
| [Inventory PnL from mids](problems/inventory-pnl/) | Easy | Citadel |
| [Best contiguous PnL streak](problems/kadane-pnl/) | Medium | Citadel |
| [Two clips that sum to a target](problems/pair-notional/) | Easy | Citadel |
| [Rolling maximum of a quote](problems/window-max/) | Medium | Citadel |
| [Correlation in milli-units](problems/corr-milli/) | Medium | Citadel |
| [Vol-targeted position](problems/vol-target/) | Medium | Citadel |
| [Volume-clock bars](problems/volume-bars/) | Easy | HRT |
| [Add, cancel, and match a small book](problems/limit-book/) | Hard | HRT |
| [LRU cache of last quotes](problems/lru-quotes/) | Medium | HRT |
| [Lower median of a print stream](problems/median-stream/) | Hard | HRT |
| [Fixed ring of market events](problems/ring-buffer/) | Easy | HRT |
| [Read a FIX-like order line](problems/fix-like/) | Easy | HRT |
| [Best bid and offer after each update](problems/top-of-book/) | Easy | HRT |
| [FIFO queue at one price](problems/queue-position/) | Medium | HRT |
| [Integer binomial call](problems/binomial-call/) | Hard | Jane Street |
| [Seeded Monte Carlo call](problems/monte-carlo-call/) | Medium | Jane Street |


### Probability · 20 exercises

| Exercise | Difficulty | Practice style |
|---|---|---|
| [Expected face of a fair die](problems/die-ev/) | Easy | Jane Street |
| [Chance two dice sum to 7](problems/two-dice-seven/) | Easy | Jane Street |
| [At least one six in four rolls](problems/at-least-one-six/) | Easy | Jane Street |
| [Expected flips until the first heads](problems/flips-until-heads/) | Easy | Jane Street |
| [A rare flag and a noisy screen](problems/bayes-screen/) | Medium | Jane Street |
| [Two of three envelopes](problems/switch-envelope/) | Medium | Jane Street |
| [Expected larger face](problems/max-two-dice/) | Medium | Jane Street |
| [An ace, given that the card is red](problems/red-ace/) | Easy | Jane Street |
| [Two random cuts and a triangle](problems/two-cuts/) | Hard | Jane Street |
| [At least one winning ticket](problems/two-tickets/) | Medium | Jane Street |
| [Flips until heads-heads](problems/wait-for-hh/) | Hard | Jane Street |
| [A martingale stopped after three losses](problems/capped-martingale/) | Medium | Jane Street |
| [Fair gambler's absorption](problems/fair-ruin/) | Medium | Jane Street |
| [Fair coin or two-headed coin](problems/two-headed-coin/) | Medium | Jane Street |
| [Expected rolls to see every face](problems/coupon-faces/) | Hard | Jane Street |
| [Matching ranks in two cards](problems/pocket-pair/) | Easy | Jane Street |
| [One optional reroll](problems/reroll-once/) | Medium | Jane Street |
| [You get filled when you are wrong](problems/bid-gets-hit/) | Hard | Jane Street |
| [Two hypotheses, two flips](problems/biased-update/) | Medium | Jane Street |
| [A one-lot spread that sometimes fills](problems/maker-spread/) | Hard | Jane Street |


### Mental math · 10 exercises

| Exercise | Difficulty | Practice style |
|---|---|---|
| [Two digits by one digit](problems/mul-2x1/) | Easy | Jane Street |
| [Two digits by two digits](problems/mul-2x2/) | Medium | Jane Street |
| [Three digits by one digit](problems/mul-3x1/) | Medium | Jane Street |
| [Percent of a round lot](problems/percent-of/) | Easy | Jane Street |
| [A fraction as a percent](problems/frac-percent/) | Easy | Jane Street |
| [Mid of a two-sided quote](problems/mid-price/) | Easy | Jane Street |
| [PnL from a size and a price change](problems/qty-pnl/) | Easy | Jane Street |
| [A price move in basis points](problems/move-in-bps/) | Medium | Jane Street |
| [Exact division](problems/even-divide/) | Easy | Jane Street |
| [Mixed desk screen](problems/desk-screen/) | Hard | Jane Street |


Exercises and the original 30 coding solutions come from [QuantLeak Practice](https://quantleak.zip/practice). The 20 probability puzzles and 10 mental-math drills include offline coding variants. Jane Street, Citadel and HRT are editorial style labels for practicing different skills. They do not establish interview provenance.
