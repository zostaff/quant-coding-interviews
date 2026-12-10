# 量化面试编程练习

![Quant Coding Interviews — 130 − 80 = 50](assets/drawdown.svg)

**简体中文** · [English](README.md) · [在线训练器](https://quantleak.zip/practice)

60 道练习，涵盖限价簿撮合、条件概率和交易台心算。每题含 Python、C++ 和 Rust 参考解答，共用一套输入输出测试。

## 从这三题开始

| 练习 | 挑战 |
|---|---|
| [最大回撤](problems/max-drawdown/) | 一次扫描找出从历史高点到随后低点的最大跌幅。 |
| [知情卖方](problems/bid-gets-hit/) | 卖方看得到真实价值。已知对方愿意成交，你还愿意出同样的价格吗？ |
| [限价簿撮合](problems/limit-book/) | 处理挂单、撤单和部分成交，保持价格优先、时间优先。 |

## 本地运行

只测 Python 需要 Python 3.9 或以上版本。测试全部三种语言还需要 C++17 编译器和 rustc。

```sh
git clone https://github.com/zostaff/quant-coding-interviews.git
cd quant-coding-interviews
python3 check.py max-drawdown --lang python
```

运行 `python3 check.py` 可执行全部 576 项检查（192 组样例 × 3 种语言）。

## 题库

<details>
<summary><strong>编程</strong> · 30 题</summary>

| 题目 | 难度 | 练习风格 |
|---|---|---|
| [最大回撤](problems/max-drawdown/) | 简单 | Citadel |
| [一次买卖的最大收益](problems/best-trade/) | 简单 | Citadel |
| [成交量加权均价](problems/vwap-print/) | 简单 | Citadel |
| [时间加权均价](problems/twap-print/) | 简单 | Citadel |
| [滑动窗口求和](problems/window-sum/) | 简单 | HRT |
| [滑动窗口整数均值](problems/window-mean/) | 简单 | Citadel |
| [滑动窗口二阶矩](problems/second-moment/) | 中等 | Citadel |
| [千分位夏普比率](problems/sharpe-milli/) | 中等 | Citadel |
| [零目标收益的索提诺比率](problems/sortino-milli/) | 中等 | Citadel |
| [滞后信号回测](problems/signal-backtest/) | 简单 | Citadel |
| [用基点表示凯利比例](problems/kelly-bps/) | 中等 | Citadel |
| [因子盈亏归因](problems/factor-pnl/) | 简单 | Citadel |
| [订单流不平衡](problems/order-flow-imbalance/) | 简单 | HRT |
| [按价格变动方向求和](problems/tick-rule/) | 简单 | HRT |
| [按中间价计算持仓盈亏](problems/inventory-pnl/) | 简单 | Citadel |
| [最大连续盈亏](problems/kadane-pnl/) | 中等 | Citadel |
| [寻找目标名义金额的两笔交易](problems/pair-notional/) | 简单 | Citadel |
| [滑动窗口最高报价](problems/window-max/) | 中等 | Citadel |
| [以千分位表示相关系数](problems/corr-milli/) | 中等 | Citadel |
| [按目标波动率调整仓位](problems/vol-target/) | 中等 | Citadel |
| [按成交量划分行情柱](problems/volume-bars/) | 简单 | HRT |
| [限价簿的挂单、撤单与撮合](problems/limit-book/) | 困难 | HRT |
| [最新报价的 LRU 缓存](problems/lru-quotes/) | 中等 | HRT |
| [成交流的下中位数](problems/median-stream/) | 困难 | HRT |
| [市场事件环形缓冲区](problems/ring-buffer/) | 简单 | HRT |
| [解析类 FIX 订单报文](problems/fix-like/) | 简单 | HRT |
| [更新后的最优买卖价](problems/top-of-book/) | 简单 | HRT |
| [同价位订单的先进先出队列](problems/queue-position/) | 中等 | HRT |
| [二叉树看涨期权定价](problems/binomial-call/) | 困难 | Jane Street |
| [固定种子的蒙特卡洛看涨期权定价](problems/monte-carlo-call/) | 中等 | Jane Street |

</details>

<details>
<summary><strong>概率</strong> · 20 题</summary>

| 题目 | 难度 | 练习风格 |
|---|---|---|
| [公平骰子的期望点数](problems/die-ev/) | 简单 | Jane Street |
| [两枚骰子点数之和为 7 的概率](problems/two-dice-seven/) | 简单 | Jane Street |
| [四次投掷中至少出现一个 6](problems/at-least-one-six/) | 简单 | Jane Street |
| [首次正面之前的期望投掷次数（含最后一次）](problems/flips-until-heads/) | 简单 | Jane Street |
| [低基率事件与筛查误报](problems/bayes-screen/) | 中等 | Jane Street |
| [三信封换选问题](problems/switch-envelope/) | 中等 | Jane Street |
| [两枚骰子中较大点数的期望](problems/max-two-dice/) | 中等 | Jane Street |
| [已知是红牌时抽到 A 的概率](problems/red-ace/) | 简单 | Jane Street |
| [随机切两刀组成三角形的概率](problems/two-cuts/) | 困难 | Jane Street |
| [已知至少一张票中奖](problems/two-tickets/) | 中等 | Jane Street |
| [连续两次正面所需的投掷次数](problems/wait-for-hh/) | 困难 | Jane Street |
| [连续三次亏损后停止加倍下注](problems/capped-martingale/) | 中等 | Jane Street |
| [公平赌局的破产概率](problems/fair-ruin/) | 中等 | Jane Street |
| [公平硬币还是双面正面硬币](problems/two-headed-coin/) | 中等 | Jane Street |
| [集齐骰子所有点数的期望次数](problems/coupon-faces/) | 困难 | Jane Street |
| [两张牌点数相同的概率](problems/pocket-pair/) | 简单 | Jane Street |
| [允许重掷一次的最优策略](problems/reroll-once/) | 中等 | Jane Street |
| [知情卖方成交后的条件期望](problems/bid-gets-hit/) | 困难 | Jane Street |
| [两种假设与两次抛掷](problems/biased-update/) | 中等 | Jane Street |
| [一手双边报价的期望收益](problems/maker-spread/) | 困难 | Jane Street |

</details>

<details>
<summary><strong>心算</strong> · 10 题</summary>

| 题目 | 难度 | 练习风格 |
|---|---|---|
| [两位数乘一位数](problems/mul-2x1/) | 简单 | Jane Street |
| [两位数乘两位数](problems/mul-2x2/) | 中等 | Jane Street |
| [三位数乘一位数](problems/mul-3x1/) | 中等 | Jane Street |
| [整手数量的百分比](problems/percent-of/) | 简单 | Jane Street |
| [分数转百分数](problems/frac-percent/) | 简单 | Jane Street |
| [双边报价的中间价](problems/mid-price/) | 简单 | Jane Street |
| [按数量与价格变动计算盈亏](problems/qty-pnl/) | 简单 | Jane Street |
| [将价格变动换算为基点](problems/move-in-bps/) | 中等 | Jane Street |
| [整除速算](problems/even-divide/) | 简单 | Jane Street |
| [交易台综合心算](problems/desk-screen/) | 困难 | Jane Street |

</details>

题目及原有的 30 道编程题解来自 [QuantLeak Practice](https://quantleak.zip/practice)。本仓库为 20 道概率题和 10 种心算训练补充了可在本地运行的编程版本。Jane Street、Citadel 和 HRT 是编者按技能设置的练习风格标签，并不代表题目出自这些公司的面试。
