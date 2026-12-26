# Sudoku · Android 原生数独求解工具

> **Research report:** [Five Extreme Sudoku Puzzles, Sudoku Studio, and the Limits of Forcing-Chain Claims](SUDOKU-SOLVER-RESEARCH.md) — reproducible solver comparisons, technique-definition boundaries, and the rationale for this project's AI-assisted research standards.

> **Research report:** [Seventeen Clues, 49,158 Puzzles, and the Cost of Logical Deduction](assets/sudoku17-49158/RESEARCH.md) — complete-corpus ratings, zero fallback placements, and single-worker throughput.

**协作者和 AI 编码助手请先读 [总需求和下一步的计划](总需求和下一步的计划.md)。** Rust 技巧的正确性验证和 Android 接入分开评审。

应用使用 Kotlin 和 Jetpack Compose，计算由 Rust 通过 JNI 提供。支持 Android 7.0 及以上的 arm64-v8a、x86_64 设备，运行时可离线使用。

**Rust 目录已对齐 YZF 的 70 项**，包含 69 项逻辑技巧和 1 项需单独请求的答案揭晓。目录覆盖不代表每种变体都已实现。详见[技巧实现与测试](NATIVE.md#rust-技巧目录)和[公开题库逐盘结果](逻辑基准.md)。

**Android 可使用 69 项逻辑技巧**。提示保留先讲解、再应用的流程，复杂步骤可查看候选着色、连线和分支依据。「测难度」显示 SE 风格峰值、累加、ER、EP、ED 和同轨迹 YZF 基础分。启动时显示空盘。点预设难度并确认「应用」就会生成新题，也可用「自定义」指定 17 到 45 个已知数。点「开始挑战」才计时。「继续上局」暂时停用。

## Acknowledgements

Our deepest thanks go to [Kyouyama Kazusa (@kyoyama-kazusa)](https://github.com/kyoyama-kazusa), the developer of [Sudoku Studio](https://github.com/kyoyama-kazusa/Sudoku). His extensive work on advanced and rarely implemented Sudoku techniques, and especially the publicly available C# implementations, has been the principal upstream reference for much of the later development of our logical solving engine. This project owes a great deal to his generosity in sharing that work. Our independent Rust adaptations, optimizations, and regression tests also aim to contribute useful findings back to the upstream project.

We sincerely thank our project collaborator [@ryoumiyahayato](https://github.com/ryoumiyahayato), and everyone who has genuinely contributed to development, migration, testing, internationalization, and maintenance. These contributions have made the native Android and Rust project possible.

We acknowledge [OpenAI Codex](https://openai.com/codex) and OpenAI Dots for their substantial AI-assisted implementation, migration, code review, testing, and research work. We also acknowledge Claude for its essential assistance with the original web solver and the early development of the project. AI-generated implementations and claims remain subject to human review, source inspection, and independent verification.

We gratefully acknowledge Bernhard Hobiger, the original author of [HoDoKu](https://hodoku.sourceforge.net/en/index.php), and its subsequent maintainers for their contributions to human-style solving techniques, educational resources, and difficulty evaluation. HoDoKu's default technique scores are an important reference for our own difficulty reporting.

For the original upstream licenses, source snapshots, and the distinction between ported code and research references, see [Third-party notices](THIRD_PARTY_NOTICES.md).

## 真机测试

- 验证最新代码，请下载 [主分支构建](https://github.com/Serpens-HBC672/Sudoku-Research/actions/workflows/android-native.yml?query=branch%3Amain) 的 `Sudoku-Android-Preview`，登录 GitHub 后解压安装 `-android-test.apk`。它可与正式包并排使用，测试签名可能随构建变化。
- [v4.0.0-alpha.2 的安装包、校验值与说明](https://github.com/Serpens-HBC672/Sudoku-Research/releases/tag/v4.0.0-alpha.2) 对应此前的预发布版本，不包含本轮迁移。原签名的 `-android.apk` 会更新同包名的 3.x 或 4.x 正式签名版。**网页存档尚未迁移，覆盖前请导出重要题面。** 已安装独立「数独·经典」的设备可以继续并排对照，详见[安装说明](NATIVE.md#真机并排对照)。

反馈时请附 Android 版本、设备型号、安装包名称、81 位题面和复现步骤。若涉及候选数，请写明修改过哪些格子。

## 开发入口

- 常规改动在最新 `main` 上开发，高风险变更可走主题分支和合并请求。阅读 [构建、测试与签名发布指南](NATIVE.md)。
- 在 [原生 CI](https://github.com/Serpens-HBC672/Sudoku-Research/actions/workflows/android-native.yml) 查看自动化测试和预览包。
- [旧版归档](https://github.com/Serpens-HBC672/Sudoku-Research/tree/legacy/web-final) 用于对照。主工程中不引入旧前端、旧打包链或私下分享的测试工具。
