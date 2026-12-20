# 数独求解器性能基准

两份对照均使用仓库的 57 题基准集，Rust 测试提交为 `41ff94132b73eb8a1b778bed5b1a7a6d91f7d7d2`。所有实测运行的终盘均逐格匹配题库标准答案。 [基准题库](../../fixtures/benchmark.txt)

| 对照 | Rust 整轮中位数 | 对照耗时 | 对照 ÷ Rust |
| --- | ---: | ---: | ---: |
| Rust 与题库中的历史 JS 记录 | 15.806 秒 | 714.028 秒 | 45.17× |
| Rust 与 YZF 内嵌 WASM 的同机实测 | 13.749 秒 | 76.451 秒 | 5.56× |

历史 JS 数字是题库记录的逐题用时之和。YZF 和 Rust 的同机实测取各自三轮求解用时之和的中位数。详细计时边界与逐题分析见各自报告。

- **Rust 与历史 JS**　[基准报告](rust-vs-historical-js/report.md) · [57 题逐题数据](rust-vs-historical-js/per-puzzle.csv) · [70 项 Rust 技巧命中](rust-vs-historical-js/technique-hits.csv) · [Rust 原始记录](rust-vs-historical-js/rust-runs.jsonl)
- **Rust 与 YZF WASM**　[对照报告](rust-vs-yzf-wasm/report.md) · [57 题逐题数据](rust-vs-yzf-wasm/per-puzzle.csv) · [70 项 YZF 默认技巧](rust-vs-yzf-wasm/yzf-default-techniques.csv) · [YZF 原始记录](rust-vs-yzf-wasm/yzf-runs.jsonl) · [Rust 原始记录](rust-vs-yzf-wasm/rust-runs.jsonl)
