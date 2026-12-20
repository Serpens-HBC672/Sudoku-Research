# Contributor：C++ WASM 与主线 Rust 数独技巧差异

## 对照基线

- 协作者分支 `Codex/Collaborator-DisAssembly` 的上传提交 [`8976c8b`](https://github.com/Serpens-HBC672/Sudoku-Research/commit/8976c8b45eb62a6979ee0458f2766583c17af5b4)，文件 `sudoku_wasm.wasm`，SHA-256 `d4487820c51bb72f85d82ee08e0d7afcc1eba43da4ea3fd3c4b6aec2f2b2dba0`。
- 主线只读基线 [`f0a79d4`](https://github.com/Serpens-HBC672/Sudoku-Research/commit/f0a79d43da58073ff059c4bb60c45f0ddea7102d)。以 [Rust 注册表](https://github.com/Serpens-HBC672/Sudoku-Research/blob/f0a79d43da58073ff059c4bb60c45f0ddea7102d/native/core/src/techniques/mod.rs) 和同版[公开 57 题](https://github.com/Serpens-HBC672/Sudoku-Research/blob/f0a79d43da58073ff059c4bb60c45f0ddea7102d/fixtures/benchmark.txt)为准。这不是上次 63 项逻辑的旧基线。
- WASM 用隔离的 Node WebAssembly 实例执行，不是从可见字符串数条目。经 Emscripten 的 Engine 方法注册恢复调用入口，读 `techniques_json`、`next_step_json`、`all_steps_json` 与两种致命模式专项接口。实际二进制本体保持原样；不把探针、生成数据、私有 ZIP 或反汇编全文入库。

## 1. 主线还没有的三个正式技巧入口

WASM 实际返回 **73 项（72 个逻辑条目、1 个答案揭晓）**，Rust **70 项（69 个逻辑条目、1 个答案揭晓）**。归一大小写，另将 `LockedCandidates` 对到 `lockedCandidate`、`JE` 对到 `juniorExocet`，共有 70 个键；Rust 独有键为 0。

| WASM 目录项 | Rust 对照 | 后续验证优先级 |
| --- | --- | --- |
| 71 · `BorescoperDeadlyPattern3` | 没有独立入口，不等于现有唯一矩形 | 找三数字正例，以及加一个逃逸候选后不应删数的反例；明确唯一解前提 |
| 72 · `BorescoperDeadlyPattern4` | 没有独立入口，不是把三数字版改个名字 | 找独立四数字正例，确认合法排列、可交换完成与各出口约束 |
| 73 · `QiuDeadlyPattern` | 没有独立入口，不能从 `uniqueRectangle` 直接推定覆盖 | 先取一个最小可复验分型；WASM 有专用扫描接口，二进制还能看到 Type 3 Hidden Set、Type 4、External Type 1、Dual 等标签，尚未逐型命中 |

调用 `deadly_patterns_json`（3 或 4 数、掩码 31、每盘最多回传 20 条）和 `qiu_deadly_patterns_json`（掩码 255、每盘最多回传 20 条），各跑同一组 57 个初盘，**171 次查询成功、0 命中、0 无效回执**。这证明接口可调用，不证明算法全部分型或迁移正确，也不代表技巧无用。下一步需要每项至少一个公开正例；不要把 WASM 返回的参考解作为找法依据。

`Burring Loop`、`Almost JE4`、`Fireworks Exocet` 和嵌套证明/评分工具在二进制中能找到标签或解释，但未进入本次读取的 73 键列表，不另计新技巧；尚未证实它们具体从哪个开关或调用路径产生动作。旧网页归档的 Nishio 也不能凭历史记录算成这份 WASM 的新入口。

## 2. 同名技巧：已跑出的差异

57 题分别从干净初盘按各自默认表查首步。两端输出按“动作、格、数字”归一；不按文字、布局或排列顺序判断。同名 44/57，动作集合相同 43/57，二者均相同 42/57。余下 15 题包括 12 题名称和动作都不同、2 题同名但动作不同、1 题不同名但动作相同。

| 对照项 | 实测结果 |
| --- | --- |
| 默认选步顺序 | WASM 隐性单数在显性单数前，显性三数组在隐性数对前；Rust 两处都反过来。不要把排序差异当成技巧漏判。 |
| Junior Exocet · #22 | Rust 与 WASM 都删 `r7c9≠3`；WASM 的 X-Rule 还删 `r1c7≠7`。 |
| Junior Exocet · #41 | 两者都删 `r2c4≠2`；WASM 此步还给 X-Rule 的 `r3c2≠9`，以及 Mirror Check 的 `r1c8≠5`、`r2c4≠7/9`、`r2c5≠2`、`r2c6≠2`。这是同状态的批量删数差异，不等于 Rust 后续永远无法删这些数。 |
| g-Whip / 分组动态链 · #25、#38、#39 | WASM 选择带分组节点的 g-Whip，长度分别为 11、11、16。Rust 首步归 `dynamicChain` 的 `groupedDynamicChain`。#25、#38 删不同位置；#39 都删 `r1c1≠5`。不能据此说 Rust 没有 `gWhip`。 |
| SK Loop / GSP | #21 两端首步 SK Loop 的 13 个删数逐项相同；#47、#48、#50–54 两端首步 GSP 动作相同。这里只验证这些样本，不宣称全分型等价。 |

**安全校验**：WASM 的 57 个首步共 39 次填数、91 次删数。没有错填、误删正解候选或删空格子。独立 Python MRV 检查 57 个原题均与公开答案唯一一致，并把 91 个待删数逐一强制加回原题，每次均无解。独立求解只验动作，不参与两端选步；无解见证也不替代技巧本身的数学证明。

## 3. 同名技巧：二进制和源码线索，未逐型对打

- **Junior Exocet**：WASM 目录另有 `withJEPOM=false`，二进制有相应模板枚举说明。Rust [`junior.rs`](https://github.com/Serpens-HBC672/Sudoku-Research/blob/f0a79d43da58073ff059c4bb60c45f0ddea7102d/native/core/src/techniques/advanced/junior.rs#L248) 已有普通、联动和双重框架，Senior/Weak 亦存在。本轮真正锁定的是 #22/#41 的 X-Rule/Mirror Check 删数；不要把已存在的 Double JE 又注册一遍。
- **Complex AIC / AMSLS**：WASM 目录有 `withAMSLS=false`，并含 AMSLS/AMSLS+ALS 复合连接的标签。Rust [`fish_blossom.rs`](https://github.com/Serpens-HBC672/Sudoku-Research/blob/f0a79d43da58073ff059c4bb60c45f0ddea7102d/native/core/src/techniques/advanced/fish_blossom.rs#L457) 现有 ALS/UR 和奇环等链证据，但没有同名 AMSLS 复合链开关。单独的 MSLS detector 不等于已接入 AIC 图；开关打开后的正例未跑通。
- **MSLS**：WASM 目录 `withIrregular=true`；二进制说明可混用行、列、宫最小覆盖并合并等价最小覆盖。Rust 也已实现[非矩形 MSLS](https://github.com/Serpens-HBC672/Sudoku-Research/blob/f0a79d43da58073ff059c4bb60c45f0ddea7102d/native/core/src/techniques/advanced/msls_nonrect.rs#L36)，由多个单元切片搜索、经零秩检查。应比较同一盘面的真值/链接名额和覆盖枚举范围，不应重复立项为缺失技巧。
- **Death Blossom / Fireworks / Burring Loop**：二进制文字区分经典花瓣、Death Blossom Complex Types 1/2/3（Type 3 含 MSLS 验证）、多种 Dual Fireworks，以及 Burring Loop 的分支。Rust 已有经典花瓣、普通 Fireworks 和 Blossom Loop。上述标签只提供选题方向，不算已验证实现差异，不将它们直接当同义词或新增正式键。

## 4. 当前停步与建议

- 同版本 Rust 核心单测 **44/44**；按 69 个逻辑键完整回放，**52/57 解出，4,441 步**，停于 #21、#22、#24、#39、#40。
- 对这五题用原始 givens、当前格值及 81 格候选掩码构造相同状态，逐格核对后，WASM 默认 `next_step_json` 和 `all_steps_json` 都只给出 `BruteForce` 揭晓。这份新 C++ WASM 没在这些快照上给出经本次观测的逻辑下一步；不能拿旧 JS 的 Nishio 输出替它记功，也不把揭晓计入解出率。
- 建议分开做两件事：**先用 #22/#41 固化能复现的初级飞鱼差异**；**为 3 个缺失入口找最小公开正反例**。AMSLS、复杂花瓣等先补分型证据，再决定扩展旧键还是新增动作。不为对齐二进制改默认排序，不触碰 Android、UI、CI 或 Release。
