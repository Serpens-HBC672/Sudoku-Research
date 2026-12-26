# Tdoku Rust 移植性能优化

[puzzles-1000.txt](puzzles-1000.txt) 是实际计时使用的原始输入。每行按行优先顺序编码一个 81 字符题面，点号表示空格。第 1–57 行来自 [项目基准题库](../../fixtures/benchmark.txt)。第 58–1000 行从 [Tdoku 去重前的 5 号基准题库](https://github.com/Serpens-HBC672/Sudoku-Research/blob/009e7cdb8d069afd7073e057449ac6af5fc9958a/assets/tdoku/data/puzzles5_forum_hardest_1905_11+%20%28SE%2011+%29) 去重、排序并过滤冲突后，用 Python `random.Random(42).sample` 抽取。两版对这 1,000 道题的唯一解判定一致。

同一台 x86-64 Cloud 主机（AMD EPYC 9V45）单线程运行优化构建。C++ 是 [Tdoku 上游 af42618](https://github.com/t-dillon/tdoku/tree/af426180dc53aef89b82868e7b3fdfcf42165654)，使用 `-O3 -msse4.2`。Rust 使用 1.88 release（LTO 关闭），调用 `BruteForceSolver::Tdoku.check`。原版计数上限为 2，Rust 同样找到第二个解就停止。每轮重复同一批题 20 遍，取 5 轮的中位数并折算为每批耗时，读盘和解析在计时之外。

| 题集 | 优化前 C++ SIMD | 优化前 Rust SIMD | 复测 C++ SIMD | 优化后 Rust SIMD |
| --- | ---: | ---: | ---: | ---: |
| 57 道项目基准题 | 2.08 ms | 7.12 ms | 1.85 ms | 5.75 ms |
| 943 道 Tdoku 难题 | 64.37 ms | 211.98 ms | 64.34 ms | 185.04 ms |
| 1,000 道题整批测量 | 66.35 ms | 218.26 ms | 66.48 ms | 186.20 ms |

Rust 整批耗时下降 14.7%，与上游的耗时比从 3.29 降到 2.80。优化前的插桩记录约 397 万次宫传播、248 万次带区传播和 6.8 万次分支选择。[Rust 实现](../../native/core/src/tdoku.rs) 改为用工作列表重查受影响的宫和带区，跳过无变化时重复的 SIMD 掩码计算。复测中两类传播分别约 169 万次和 144 万次。

本分支的新一轮[正式原生三方计时、独立解校验及复现说明](native-comparison.md)另页记录；上表保留为原主线的历史测量。
