# Quant Coding Interviews
English · [简体中文](README.zh-CN.md)

60 quant interview exercises, each with a runnable Python, C++ and Rust solution. Work through 30 coding problems, 20 probability puzzles and 10 mental-math drills. The probability and arithmetic tracks add offline coding variants to the original browser exercises.

[Open the trainer](https://quantleak.zip/practice) · [Start with maximum drawdown](problems/max-drawdown)

## Run locally

Requires Python 3.9+. To test C++ or Rust, install a C++17 compiler or rustc respectively. Use --lang to select just one language.

```sh
python3 check.py max-drawdown --lang python
python3 check.py
```

Style labels are editorial practice tracks. Jane Street emphasizes probability and pricing, Citadel data and risk, and HRT microstructure and systems. They make no claim about which company asked a question. Statements and original coding solutions are sourced from [QuantLeak Practice](https://quantleak.zip/practice).

## Coding

| Problem | Difficulty | Style |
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

## Probability

| Problem | Difficulty | Style |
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

## Mental math

| Problem | Difficulty | Style |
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
