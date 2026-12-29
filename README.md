# Sudoku-Research · Android 原生数独与求解研究

> **Research report:** [259 Runner-Hours Later — How Much Sudoku Logic Does a Second Buy?](research/tdoku-set4/RESEARCH.md) — 2,086,546 puzzles, 14,944 paired tests, [832 rejected steps](research/tdoku-set4/CORRECTNESS.md) and [three Dynamic Nishio rescues](research/tdoku-set4/CHALLENGES.md).

> **Research report:** [89 Steps Later — The Return of the “Rogue Technique” on Puzzle #33](research/puzzle-33/RESEARCH.md) — klcc230’s Gemini-assisted proof, a four-digit template audit and 1,904 propagation calls behind four legacy hints.

> **Research report:** [16,037 Logical Stalls — How Far Can Modern Sudoku Solvers Go?](research/hardest-1905/RESEARCH.md) — 48,635 puzzles, a 721-case comparison across three engines, and 45 [rejected Exocet steps](research/hardest-1905/CASES.md) with reproducible candidate states.

> **Research report:** [Six Extreme Sudoku Puzzles and the 42nd Elimination](assets/sixth-stall/RESEARCH.md) — a shared 214-candidate stall and three ways to get Rust moving again.

> **Research report:** [One Puzzle, Many Languages — A Fixed-Trace Dynamic Nishio Performance Study](DYNAMIC-NISHIO-BENCHMARK-RESEARCH.md) — a 257-step exact-match benchmark, 45,312 propagation calls, a unified leaderboard, optimized implementations, and reproducible timing data.

> **Research report:** [Five Extreme Sudoku Puzzles, Sudoku Studio, and the Limits of Forcing-Chain Claims](SUDOKU-SOLVER-RESEARCH.md) — reproducible solver comparisons, technique-definition boundaries, and the rationale for this project's AI-assisted research standards.

> **Research report:** [Seventeen Clues, 49,158 Puzzles, and the Cost of Logical Deduction](assets/sudoku17-49158/RESEARCH.md) — complete-corpus ratings, zero fallback placements, and single-worker throughput.

一个离线 Android 数独工具，同时也是研究和验证数独技巧的代码项目。界面使用 Kotlin / Jetpack Compose，计算由 Rust 经 JNI 提供；支持 Android 7.0（API 24）及以上的 arm64-v8a、x86_64 设备。不依赖远程求解服务。

## 目前支持

- 做题、自建、导入导出、唯一解校验、预设及 17–45 线索自定义出题、撤销重做、计时、主题和快捷键。
- 自动候选与手写笔记独立维护；提示先展示推理依据，再选择应用。支持普通提示、高阶优先、列出全部可用技巧、自定义提示顺序及可暂停的自动推理。
- Rust 与 Android 均提供 **76 项逻辑技巧键**；加上独立的 Brute Force 单格揭晓，共 **77 个公有目录键**。后者不参与普通逻辑查找；显示的技巧族可以有多个子型，目录数不等于穷尽所有数学变体。
- 精确求解后端可在设置中选择 MRV Backtracking、DLX 或 Tdoku（Rust 移植）；测难度报告同一轨迹的 SE 风格峰值（ER）、EP、ED、SE 累加、项目基础分、HoDoKu 参考分、步数与分类最高技巧。启用暴力补步时单独标注兜底次数；这些不是正式 Sudoku Explainer 或 HoDoKu 的外部实测分数。
- 简体中文、English、日本語、Français，支持跟随系统；界面资源随应用离线提供。

[公开 57 题逻辑基准](逻辑基准.md#当前结果)在 2026-12-26 的源码快照中使用全部 76 项逻辑、按注册顺序独立回放，52 题完成、4,441 步逐步验证；余下五题正常停步。结果不是求解器能力的上限，也不将暴力求解计作纯逻辑。

## 获取与验证

- [GitHub Releases](https://github.com/Serpens-HBC672/Sudoku-Research/releases)：已公开的正式签名 APK/AAB 与校验值。截至 2026-12-26，最近公开的原生预发布是 [v4.0.0-alpha.7](https://github.com/Serpens-HBC672/Sudoku-Research/releases/tag/v4.0.0-alpha.7)；与最新 main 不一定一致。
- [Android native CI](https://github.com/Serpens-HBC672/Sudoku-Research/actions/workflows/android-native.yml?query=branch%3Amain)：从成功构建下载 `Sudoku-Android-Preview`，解压安装 `-android-test.apk`，与正式包并存。Actions 产物需要登录，保留期 14 天；测试签名可能随构建变化。
- 正式包沿用旧应用 ID 和签名。**旧网页存档尚未迁移，「继续上局」仍未开放**，覆盖旧版本前请导出重要题面。详见[安装与并排对照](NATIVE.md#真机并排对照)。

旧网页版留在 [legacy/web-final](https://github.com/Serpens-HBC672/Sudoku-Research/tree/legacy/web-final)；[GitHub Pages 纪念版](https://serpens-hbc672.github.io/Sudoku-Research/) 为独立的历史 WASM 集成程序，不是当前 Rust/JNI 引擎。

## 文档导航

| 文档 | 内容 |
| --- | --- |
| [项目方向与开发边界](总需求和下一步的计划.md) | 长期原则、算法与研究边界；不再列已完成迁移为待办 |
| [NATIVE.md](NATIVE.md) | 当前原生架构、构建、发布、注册表、评分、交互和测试 |
| [AGENTS.md](AGENTS.md) | 给协作者及编码助手的精简入口 |
| [逻辑基准](逻辑基准.md) | 当前回放快照及历史基线，区分纯逻辑和揭晓 |
| [性能基准](benchmarks/solver-performance/README.md) · [Tdoku 优化](benchmarks/tdoku-rust-optimization/README.md) | 固定版本的实测对照、数据与复现方法 |
| [历史迁移记录](docs/history/README.md) | YZF 对齐阶段的三份协作审计（仅历史参考） |
| [致谢](ACKNOWLEDGEMENTS.md) · [第三方许可](THIRD_PARTY_NOTICES.md) | 上游来源、贡献者与许可边界 |

反馈时附设备型号、Android 版本、构建标识、81 位题面，以及可重放的操作/候选状态。研究反馈请额外注明技巧顺序、版本和首个分歧。谨向 Sudoku Studio、HoDoKu、项目协作者以及 AI 编码助手致谢。
