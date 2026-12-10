# 量化面试编程练习

![Quant Coding Interviews — 130 − 80 = 50](assets/drawdown.svg)

**简体中文** · [English](README.md) · [在线训练器](https://quantleak.zip/practice)

60 道练习，涵盖限价簿撮合、条件概率和交易台心算。每题含 Python、C++ 和 Rust 参考解答，共用一套输入输出测试。

[白板题](#四道白板题) · [备考路线](#按目标选择路线) · [全部 60 题](#题库)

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

## 四道白板题

### 1. 一次扫描找出最大回撤

某账户依次按 **100、120、90、130、80** 估值。只允许扫描一次，哪一组先后出现的高点和低点造成最大回撤？

![五次估值的价格、历史峰值和回撤](assets/running-peak-zh.svg)

只需记录两个量：截至当前的最高价，以及截至当前的最大回撤。第三笔价格为 90，回撤为 30。价格创下 130 的新高时，当前回撤归零；最后跌到 80，最大回撤变成 **50**。单调上涨时答案为零。时间复杂度 O(n)，额外空间 O(1)。

[阅读题目](problems/max-drawdown/) · [查看四组测试](problems/max-drawdown/tests.json)

### 2. 逐步回放同价位队列

两笔挂单处在同一价位。队首成交三单位，随后又有新单加入。部分成交的挂单还能保留原来的优先级吗？

![先进先出队列的五个状态](assets/fifo-replay-zh.svg)

从左往右读。订单 1 最初挂五单位，成交三单位，剩余两单位仍在队首。撤掉订单 2，再加入订单 3，最终输出两行：`1 2` 和 `3 1`。面试追问：如果给出的只是订单编号，你的数据结构要花多少时间找到并撤掉它？

[运行队列题](problems/queue-position/) · [扩展到双边限价簿](problems/limit-book/)

### 3. 给知情卖方报价

资产的真实价值等概率为 1、2 或 3。你的买价是 2，卖方知道真实价值，可以拒绝。先估算**每笔成交**的期望盈亏，再看下图。

![三种真实价值及卖方的选择](assets/adverse-selection-zh.svg)

报价前的期望价值是 2。一旦成交，真实价值只能是 1 或 2，两者仍等概率。你花 2 买入，平均价值为 1.5。如果面试官改问**每次报价**的平均盈亏，还要计入未成交的情形：(−1 + 0 + 0) / 3 = −1/3。

[尝试知情卖方题](problems/bid-gets-hit/) · [计算双边报价的期望收益](problems/maker-spread/)

### 4. 快速换算基点

价格从 125 升到 126，一共涨了多少个基点？分母用起始价格，并保留涨跌符号。

![上涨一个价格点折合 80 个基点](assets/basis-points-zh.svg)

反过来验算：从 126 跌回 125，变化约为 −79.37 个基点，因为起始价变了。可以在本地检查有符号的输入，也可以用在线训练器限时作答。

[查看测试用例](problems/move-in-bps/tests.json) · [开始限时练习](https://quantleak.zip/practice/move-in-bps)

## 按目标选择路线

| 目标 | 建议顺序 | 试着口头回答 |
|---|---|---|
| 量化研究 | [最大回撤](problems/max-drawdown/) → [滞后信号](problems/signal-backtest/) → [因子盈亏](problems/factor-pnl/) | 在收益发生之前，哪些量已经可以观测？ |
| 交易系统 | [环形缓冲区](problems/ring-buffer/) → [同价位队列](problems/queue-position/) → [限价簿](problems/limit-book/) | 部分成交或撤单后，哪些约束必须始终成立？ |
| 概率与交易 | [贝叶斯筛查](problems/bayes-screen/) → [知情卖方](problems/bid-gets-hit/) → [做市报价](problems/maker-spread/) | 哪些新信息会改变各状态的条件概率？ |
| 交易台心算 | [中间价](problems/mid-price/) → [基点](problems/move-in-bps/) → [综合训练](problems/desk-screen/) | 精算之前能否报出单位、正负号和数量级？ |

## 选择编程语言

检查器接受题目目录名和可选的语言参数。先从样例预测输出，再运行对应解答。C++ 和 Rust 每题只在临时目录编译一次。

```sh
python3 check.py max-drawdown --lang python
python3 check.py queue-position --lang cpp
python3 check.py bid-gets-hit --lang rust
```

也可以把自定义行情直接送进解答程序：

```sh
printf '5\n100 120 90 130 80\n' | python3 problems/max-drawdown/solution.py
# 50
```

每个目录都包含题面、`solution.py`、`solution.cpp`、`solution.rs` 和 `tests.json`。精确答案按输出词元逐一比较，数值题则使用测试文件指定的绝对误差。可以先在本地加入一个边界用例，再打开题解。

## 题库

### 编程 · 30 题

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


### 概率 · 20 题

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


### 心算 · 10 题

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


题目及原有的 30 道编程题解来自 [QuantLeak Practice](https://quantleak.zip/practice)。本仓库为 20 道概率题和 10 种心算训练补充了可在本地运行的编程版本。Jane Street、Citadel 和 HRT 是编者按技能设置的练习风格标签，并不代表题目出自这些公司的面试。
