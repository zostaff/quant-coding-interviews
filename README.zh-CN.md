# Quant Coding Interviews
中文 · [English](README.md)

60 道量化面试练习，每题均含 Python、C++ 和 Rust 的可执行解答、输入输出样例和本地测试。30 道编程题来自在线题库；另外 20 道概率题和 10 种心算训练在这里扩展成可编程版本。在线训练器提供计时练习。

[打开在线训练器](https://quantleak.zip/practice) · [先做最大回撤](problems/max-drawdown)

## 本地运行

需要 Python 3.9+。运行 C++ 或 Rust 解答还需要 C++17 编译器或 rustc。选用 --lang 可单独测试一种语言。

```sh
python3 check.py max-drawdown --lang python
python3 check.py
```

风格标签由编者按技能划分：Jane Street 侧重概率与定价，Citadel 侧重数据与风险，HRT 侧重市场微观结构和系统实现。标签仅用于选题。题目来源为 [QuantLeak Practice](https://quantleak.zip/practice)。

## 编程

| 题目 | 难度 | 风格 |
|---|---|---|
| [Peak-to-trough drawdown](problems/max-drawdown/) | 简单 | Citadel |
| [One round-trip in a price path](problems/best-trade/) | 简单 | Citadel |
| [Volume-weighted average print](problems/vwap-print/) | 简单 | Citadel |
| [Time-weighted average print](problems/twap-print/) | 简单 | Citadel |
| [Rolling window sum](problems/window-sum/) | 简单 | HRT |
| [Rolling integer mean](problems/window-mean/) | 简单 | Citadel |
| [Rolling second moment](problems/second-moment/) | 中等 | Citadel |
| [Sharpe in milli-units](problems/sharpe-milli/) | 中等 | Citadel |
| [Sortino against a zero target](problems/sortino-milli/) | 中等 | Citadel |
| [Lagged signal backtest](problems/signal-backtest/) | 简单 | Citadel |
| [Kelly fraction in basis points](problems/kelly-bps/) | 中等 | Citadel |
| [Factor PnL attribution](problems/factor-pnl/) | 简单 | Citadel |
| [Order-flow imbalance](problems/order-flow-imbalance/) | 简单 | HRT |
| [Tick-rule sign sum](problems/tick-rule/) | 简单 | HRT |
| [Inventory PnL from mids](problems/inventory-pnl/) | 简单 | Citadel |
| [Best contiguous PnL streak](problems/kadane-pnl/) | 中等 | Citadel |
| [Two clips that sum to a target](problems/pair-notional/) | 简单 | Citadel |
| [Rolling maximum of a quote](problems/window-max/) | 中等 | Citadel |
| [Correlation in milli-units](problems/corr-milli/) | 中等 | Citadel |
| [Vol-targeted position](problems/vol-target/) | 中等 | Citadel |
| [Volume-clock bars](problems/volume-bars/) | 简单 | HRT |
| [Add, cancel, and match a small book](problems/limit-book/) | 困难 | HRT |
| [LRU cache of last quotes](problems/lru-quotes/) | 中等 | HRT |
| [Lower median of a print stream](problems/median-stream/) | 困难 | HRT |
| [Fixed ring of market events](problems/ring-buffer/) | 简单 | HRT |
| [Read a FIX-like order line](problems/fix-like/) | 简单 | HRT |
| [Best bid and offer after each update](problems/top-of-book/) | 简单 | HRT |
| [FIFO queue at one price](problems/queue-position/) | 中等 | HRT |
| [Integer binomial call](problems/binomial-call/) | 困难 | Jane Street |
| [Seeded Monte Carlo call](problems/monte-carlo-call/) | 中等 | Jane Street |

## 概率

| 题目 | 难度 | 风格 |
|---|---|---|
| [Expected face of a fair die](problems/die-ev/) | 简单 | Jane Street |
| [Chance two dice sum to 7](problems/two-dice-seven/) | 简单 | Jane Street |
| [At least one six in four rolls](problems/at-least-one-six/) | 简单 | Jane Street |
| [Expected flips until the first heads](problems/flips-until-heads/) | 简单 | Jane Street |
| [A rare flag and a noisy screen](problems/bayes-screen/) | 中等 | Jane Street |
| [Two of three envelopes](problems/switch-envelope/) | 中等 | Jane Street |
| [Expected larger face](problems/max-two-dice/) | 中等 | Jane Street |
| [An ace, given that the card is red](problems/red-ace/) | 简单 | Jane Street |
| [Two random cuts and a triangle](problems/two-cuts/) | 困难 | Jane Street |
| [At least one winning ticket](problems/two-tickets/) | 中等 | Jane Street |
| [Flips until heads-heads](problems/wait-for-hh/) | 困难 | Jane Street |
| [A martingale stopped after three losses](problems/capped-martingale/) | 中等 | Jane Street |
| [Fair gambler's absorption](problems/fair-ruin/) | 中等 | Jane Street |
| [Fair coin or two-headed coin](problems/two-headed-coin/) | 中等 | Jane Street |
| [Expected rolls to see every face](problems/coupon-faces/) | 困难 | Jane Street |
| [Matching ranks in two cards](problems/pocket-pair/) | 简单 | Jane Street |
| [One optional reroll](problems/reroll-once/) | 中等 | Jane Street |
| [You get filled when you are wrong](problems/bid-gets-hit/) | 困难 | Jane Street |
| [Two hypotheses, two flips](problems/biased-update/) | 中等 | Jane Street |
| [A one-lot spread that sometimes fills](problems/maker-spread/) | 困难 | Jane Street |

## 心算

| 题目 | 难度 | 风格 |
|---|---|---|
| [Two digits by one digit](problems/mul-2x1/) | 简单 | Jane Street |
| [Two digits by two digits](problems/mul-2x2/) | 中等 | Jane Street |
| [Three digits by one digit](problems/mul-3x1/) | 中等 | Jane Street |
| [Percent of a round lot](problems/percent-of/) | 简单 | Jane Street |
| [A fraction as a percent](problems/frac-percent/) | 简单 | Jane Street |
| [Mid of a two-sided quote](problems/mid-price/) | 简单 | Jane Street |
| [PnL from a size and a price change](problems/qty-pnl/) | 简单 | Jane Street |
| [A price move in basis points](problems/move-in-bps/) | 中等 | Jane Street |
| [Exact division](problems/even-divide/) | 简单 | Jane Street |
| [Mixed desk screen](problems/desk-screen/) | 困难 | Jane Street |
