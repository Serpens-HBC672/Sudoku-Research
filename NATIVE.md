# 数独 · Android 原生开发与验证

这是当前原生架构、操作边界和复现入口。目录、分值、资源覆盖以实际源码为准。旧迁移的统计与指令仅见[历史协作记录](docs/history/README.md)。

## 运行与验证

构建要求以 [app/build.gradle.kts](app/build.gradle.kts)、[rust-toolchain.toml](rust-toolchain.toml) 和 [Android native CI](.github/workflows/android-native.yml) 为准。目前 Gradle 使用 JDK 21、Android SDK 36、Build Tools 35.0.0、Platform Tools、NDK 27.2.12479018，Rust 固定 1.88.0，目标为 aarch64-linux-android、x86_64-linux-android。Android Studio 设置 Gradle JDK 21，确保能找到 rustup/Cargo；用 Android SDK Manager 安装依赖，设置 `ANDROID_HOME` 或本地 `local.properties` 的 `sdk.dir`。

在仓库根执行：

```sh
rustup show active-toolchain
./gradlew :engine:test :app:testDebugUnitTest :app:lintDebug
./gradlew :app:assembleDebug
(cd native && cargo fmt --all --check)
(cd native && cargo clippy --workspace --all-targets --locked -- -D warnings)
(cd native && cargo test --workspace --locked)
```

Android 构建时 Gradle 按 ABI 调 Rust Release，NDK 链接器生成 `libsudoku_jni.so`，启用 16 KiB 页对齐；不提交编译产物。首次依赖下载需要网络，应用运行可离线。Rust 核心无需 SDK 就能独立验证：

```sh
cd native
cargo test --release --locked -p sudoku-core
cargo run --release --locked -p sudoku-core --example logic_benchmark > /tmp/sudoku-logic.jsonl
cargo run --release --locked -p sudoku-core --example hint_benchmark
```

[现行 57 题基准](逻辑基准.md#当前结果)给出按注册顺序的逐题回放和源码快照。单机测试、CI 与真实设备交互是不同证据。核心回归包含 [regression.rs](native/core/tests/regression.rs)、[Studio 技巧](native/core/tests/studio.rs)、[Studio 模式与转置](native/core/tests/studio_patterns.rs)、[Tdoku](native/core/tests/tdoku_optimized.rs) 和各 finder 单测；`engine` 测试通过宿主 JNI 动态库，`app` 的 Robolectric/Compose 测试覆盖 Android 状态与资源。例如 [用户界面单测](app/src/test/) 不能替代真机读屏、布局与流畅度。

## 获取安装包

- 本地调试 APK：`app/build/outputs/apk/debug/app-debug.apk`，有设备时 `./gradlew :app:installDebug`。最低 API 24，arm64-v8a 或 x86_64。
- [Android native](https://github.com/Serpens-HBC672/Sudoku-Research/actions/workflows/android-native.yml) 对 main、`Codex-Kotlin/**` 的 push，以及指向 main 或 `Codex-Kotlin/android-native` 的 PR 运行；也可手动触发。成功运行的 `Sudoku-Android-Preview` 包含测试 APK/AAB 和 SHA-256，保留 14 天，登录后下载。不同测试签名可能无法覆盖安装，先导出重要题面，再只卸载测试版。
- [Releases](https://github.com/Serpens-HBC672/Sudoku-Research/releases) 是公开发布的正式签名/预览包；未 publish 的签名构建只存在 Actions。未签名的 `unsigned-internal` 是短期签名输入，不可直接安装。旧网页存档尚未迁移。

### 真机并排对照

| 包 | 应用 ID | 更新行为 |
| --- | --- | --- |
| 原生正式包 | `io.github.serpenshbc672.sudoku` | 沿用原 3.x 应用 ID 和证书，可覆盖签名一致的旧版 |
| 测试包 | `io.github.serpenshbc672.sudoku.nativepreview` | 独立于正式包；不同 CI 的测试签名可能不同 |
| 历史独立经典包（如已安装） | `io.github.serpenshbc672.sudoku.classic` | 一次性历史对照包，取自 `1338524` 的 WASM 入口 |

[归档 v3.23.3-rc.3](https://github.com/Serpens-HBC672/Sudoku-Research/releases/tag/v3.23.3-rc.3) 的两个原 APK 都使用正式包名。三类包不共享存档；复制 81 位题面比较，不因对照卸载正式版或降级。历史 `-classic.apk` 不是当前 CI 的自动产物。

## 正式签名与发布

[Android Release (Native)](https://github.com/Serpens-HBC672/Sudoku-Research/actions/workflows/native-release.yml) 所用源码为最新 main。手动 Run workflow 必须选择 **main**（脚本明确验证 ref 和 HEAD），输入符合版本格式的新标签，例如 `v4.0.0-alpha.9`，实际版本按发布决策选择。

| 输入 | 结果 |
| --- | --- |
| `publish=false` | 检查、构建、正式签名；`Sudoku-Android-Signed` 保留 30 天，不创建公开 Release/标签 |
| `publish=true` + `prerelease=true` | 创建未使用的标签并公开预发布；带后缀的版本始终是预发布 |
| `publish=true` + `prerelease=false` + 无后缀 | 公开稳定版 |

**推送 v* 版本标签也会触发发布**；流程要求标签指到当前 main，不重写既有标签或覆盖 Release。普通代码或文档提交不应推送发布标签。归档采用不以 v 起头的标识。发布时避免并行运行冲突的版本任务。

- `versionName` 取标签去掉 v；正式 `versionCode = 1,000,000 + GITHUB_RUN_NUMBER`。普通 main CI 则用 `4.0.0-dev.<run number>` 和 `10000 + run number`；本地默认 4.0.0-dev/5。两个口径不可混用。
- 构建作业不接触签名密钥；独立签名 runner 不检出项目，只下载同次构建产物并检查元信息。由 `ANDROID_KEYSTORE_BASE64`、`ANDROID_KEYSTORE_PASSWORD`、`ANDROID_KEY_ALIAS`、`ANDROID_KEY_PASSWORD` 提供正式签名。禁止泄露或替换正式签名。
- APK/AAB 均核验原 v3.23.3-rc.3 证书 SHA-256 `df8ca672b00d3a77fc45f5920b44a405aeec689ce6c187b7ae29693991c2afc6`。用 `sha256sum -c SHA256SUMS.txt` 核对下载；公开发布后工作流回下载校验。AAB 用于分发平台，手机直接安装 APK。
- `./gradlew :app:assembleRelease :app:bundleRelease` 是本地未签名构建。当前公开 Release 的历史说明可能滞后于代码；实际支持项以构建对应提交中的注册表和资源为准。

## 原生架构与状态

| 模块 | 责任 |
| --- | --- |
| [app](app/) | Compose 界面、棋盘与候选绘制、消息/证明、无障碍、屏幕状态及本地化 |
| [engine](engine/) | Kotlin/JVM `SudokuEngine`、不可变 `Board/Position`、模型及 NativeEngine 协议 |
| [native/jni](native/jni/) | `NativeBridge.exchange` 主入口，接收序列化请求，返回结构化数据或错误 |
| [native/core](native/core/) | 独立纯 Rust 数独模型、生成、校验、三套精确后端、逻辑查找及评分 |
| [fixtures](fixtures/) 与 [benchmarks](benchmarks/) | 公开回归、基准、输入和证据；不作为运行时题库全部打包 |

### 候选系统、状态与内存

[board.rs](native/core/src/board.rs) 区分 `givens`（原始已知数）、`grid`（当前值）、`masks`（合法候选减去 `excluded`）和 `manual`（独立手写笔记）。以 81 位行优先数字串、0 为空表示；导入允许点号与空白。格号 0–80，单元先行、再列、再宫；候选数字 d 对应低九位的第 d−1 位。

手写笔记可包含冲突数字，但不参与逻辑搜索；显示冲突标记不等于污染候选。关闭自动候选仍可保留手写标记。擦除候选是显式排除，切换显示不恢复；若误删正解，严格查找报告 `WrongExclusion`。交互提示只在自然推理涉及错填格时建议纠正，其他错误输入原样保留。填数清除本格标记和对应同伴的该数字笔记/墓碑，无关排除保留；撤销恢复快照。独立校验不允许通过参考解伪造 finder。

Kotlin 通过 `viewModelScope`、`Dispatchers.Default` 调后台 JNI，主线程提交不可变结果；切页、换题、暂停等取消请求，已在执行的同步 Rust 调用仍可能运行至返回或预算耗尽，过期结果不再提交。Busy 立即防重入，220 ms 后才显示持续计算反馈。JNI 不跨请求保留裸指针或 JVM 引用。做题/自建各保留最多 200 条撤销历史；新实际变更才截断前进栈。原生本地存档保存当前盘面、排除、笔记、计时及设置，但历史、提示预览和自动任务不持久化。启动页 `继续上局` 仍关闭；这与存在原生快照存储并不矛盾。旧 Web 存档没有迁移。

### 用户界面与本地化

当前三个主页面为做题、自建、设置。生成成功才提交新题与高亮；取消确认保留原题。开始挑战须明确启动计时。查看答案只显示原题唯一解，不污染实盘。自建字符串和盘面分别编辑，显式转换后同步；多解显示两个见证的差异，唯一性验证后进入挑战才锁定已知数。提示先预览，再应用；可展开证据与逐条查看分支/连线。自动推理每步 0.5–10 秒，预览和展示结果各占一半，下一步最多一项在途；找不到逻辑动作时停止并允许接手，不执行揭晓。

设置支持系统/浅色/深色外观、快捷键自定义（W/A/S/D、X 默认）、耗时显示、提示模式、技巧顺序、间隔、Brute Force 开关、精确后端和语言。普通提示、高阶优先、列出全部为互斥模式。

简体中文、英语、日语、法语资源位于 [res](app/src/main/res/) 的 `values`、`values-en`、`values-ja`、`values-fr`；默认 `tools:locale="zh"`。语言入口见 `AppLanguage.kt`、`LanguageSettings.kt`，Android 13+ 采用系统 per-app locale，旧版在应用内保存选择。切换时由当前 Activity 处理语言与布局方向变更，Compose 就地更新资源；不支持的系统语言回退简中。语言打包不拆分，可离线切换。2026-12-26 源码核对：77 个公共键均在 Labels.kt 中有名称映射，四语言对应字符串资源均存在；这只是源码覆盖检查。在新增文本时同步四语言资源，保持占位参数；不翻译稳定键、协议字段。长文本优先保证理解、操作和换行，不将轻微视觉差异作为立即整体改版的理由。[国际化历史截图](artifacts/i18n-screenshots/README.md)记录当时验证，并非当前每个设备的截图。

`Reasoning.kt`、`Highlights.kt`、`ProofOverlay.kt`、`MessagePanel.kt` 对结构化 `proof` 做讲解和绘图。验证建议覆盖导入 → 校验 → 挑战 → 提示 → 应用 → 撤销/重做，自动推理 → 暂停/接手，错填/误删候选，切后台、旋转、计时、大字号、四语言与横竖屏。颜色对比度测试覆盖指定文字和网格组合（4.5:1 / 3:1）；TalkBack、焦点、触控区域及完整 WCAG 合规仍需具体环境确认。

## Rust 技巧目录

[REGISTRY](native/core/src/techniques/mod.rs) 为单一源码来源。当前 **76 个普通逻辑键**，`keys()` 另加 `bruteForce`（77 个公共键）。`android_catalog()` 提供全部 76 项逻辑，`android_ratings()` 包括单列的揭晓分值。原 YZF 69 个逻辑键保留稳定 ID 与注册相对顺序，随后增加以下七个技巧族；不把子型算成多个新增 ID。

| 新增键 | 实现 / 已有结构 |
| --- | --- |
| `extendedSubsetPrinciple` | [esp.rs](native/core/src/techniques/advanced/esp.rs) · ESP |
| `uniqueMatrix` | [unique_matrix.rs](native/core/src/techniques/advanced/unique_matrix.rs) · Type 1–4 |
| `braidAnalysisLite` | [braid_lite.rs](native/core/src/techniques/advanced/braid_lite.rs) · Braid Analysis Lite |
| `fatRing` | [fat_ring.rs](native/core/src/techniques/advanced/fat_ring.rs) · Fat/Fit Ring；原 `xyzRing` 家族的普通与分组环共用相关几何 |
| `qiuDeadlyPattern` | [qiu.rs](native/core/src/techniques/advanced/qiu.rs) · Case 1，Type 1–4 及外部规则 |
| `brokenLoop` | [broken_loop.rs](native/core/src/techniques/advanced/broken_loop.rs) · Type 1–4 |
| `reverseBug` | [reverse_bug.rs](native/core/src/techniques/advanced/reverse_bug.rs) · Type 1–4 |

`fireworks` 的 dual/triple/quadruple 和 `tripletOddagon` 的 XZ Rule 等属于已有技巧族的扩充；`Labels.kt` 按 kind 展示子型，不改变用户的注册键/排序。上述是当前检查到的入口和已有实现结构，不声称穷尽 Sudoku Studio 的所有规则。测试见 [studio.rs](native/core/tests/studio.rs) 与 [studio_patterns.rs](native/core/tests/studio_patterns.rs)。3D Sue de Coq、Anti-GSP 没有独立注册键；历史动态 Nishio 保留为研究，不在原生产生普通逻辑动作。

主要查找器按家族组织于 [techniques](native/core/src/techniques/)：Singles/子集/鱼形/锁定候选/GSP、翼与唯一性、ALS/AHS 与 AIC、复杂鱼和花环、强制链、MSLS 与 Exocet 等。当前 finder 的实际边界、局部证明、枚举上限与首步顺序由源代码和测试定义。预算耗尽只能意味着未知/未找到，不构成矛盾。不能从名字或零命中推断完整覆盖。

### 逻辑、交互与评分的三种口径

- `search(board, order, false)` 是严格首个命中，检查原题唯一性、错填与排除；`all=true` 列出每个命中的技巧。混合目录跳过 `bruteForce`；仅单独请求该键才按实时候选数最少、行优先顺序揭晓一格。
- `hint` 可以在错填临时清空的视图上找自然动作并提出针对性纠正；列表对同一纠正格去重。普通无逻辑命中的内部 `advanced` 候选揭晓仅在 Android 手动开启 Brute Force 时显式转为暴力提示；关闭则不应用，自动推理遇到它停步。
- Android 默认顺序按 SE 分值、同分按项目基础分升序；高级模式按 SE 降序；用户自定义保存有效键、自动补入新键。注册表原顺序（公开逻辑基准）、默认 UI 和评级回放并非必然同路。
- [rating.rs](native/core/src/techniques/rating.rs) 对原题使用全 76 项逻辑并稳定按 SE、YZF 基础分升序回放，独立于玩家提示排序。项目 SE 风格分值用百分之一整数记账：ER 为全程峰值、EP 为首次填数及此前峰值、ED 为首步分值；另有 SE 累加、YZF 基础分累加、HoDoKu 参考分累加、步数、峰值次数、分类最高技巧与最高纯逻辑技巧。
- Brute Force 开启时评级停步可显式揭晓一格并重试逻辑，分值为项目 SE 12.00、YZF 基础分 1,000、HoDoKu 参考分 10,000；报告单列兜底次数。关闭时保留未完成轨迹，不能把它标为已完成的最终评级。
- HoDoKu 参考分采用可对应的 [StepConfig](https://github.com/PseudoFish/Hodoku/blob/c37fe90bf1da7a95485d8f32a79060fa27dae47b/src/sudoku/Options.java) 代表分或本项目扩展分；YZF 也是目录基础分，不包含上游所有子型增量。因此同轨迹三类分数有比较意义，但不能冒称真实 SE 或外部 HoDoKu/YZF 输出。

### 精确求解、生成及 SIMD

[brute_force.rs](native/core/src/brute_force.rs) 提供 MRV Backtracking（[generate.rs](native/core/src/generate.rs)）、DLX（[dlx.rs](native/core/src/dlx.rs)）和 Tdoku（[tdoku.rs](native/core/src/tdoku.rs)），默认 DLX。每个精确后端独立判断无解、唯一解或至少两解，搜索上限不等于唯一性；多解可报告两个见证的差异格。Android 设置的后端用于校验/测难度及查看答案和开启 Brute Force 的手动提示；普通关闭兜底的提示/自动推理走默认后端核验，不将精确解作为逻辑 finder 的推理输入。

生成采用随机最少候选优先回溯与唯一性挖空，预设简单/中等/困难目标 40/51/57 空格，最多 15 次选最大挖空结果（实际可能更少）；它不是 SE 难度划分。自定义 17–45 线索，22 以上优先挖空至目标，低线索或未满足时用原版的 1,000 个 Royle 17 线索种子做行列/宫带交换、数字置换和可选转置等保解变换，再补到指定数目。[运行时种子](native/core/src/seeds17.txt) 与 [49,158 盘面研究资产](assets/sudoku17-49158/) 独立，不把全部研究库当运行时依赖。

Tdoku 是 t-dillon/tdoku 的 Rust 适配：x86_64 在 AVX2、POPCNT 运行时检测通过时采用 packed 后端；通用传播的 [simd.rs](native/core/src/tdoku/simd.rs) 提供 128-bit SSE2、AArch64 NEON 或标量回退。[优化对照与原始数据](benchmarks/tdoku-rust-optimization/README.md)保留固定版本的测量，不能把研究中的桌面 AVX-512 作为 Android 硬件要求。有关出处及许可见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

### 如何添加或验证技巧

1. 按共享数学结构组织只读 finder `fn(&Board) -> Option<Deduction>`，有明确的前提、模式格与动作。复用候选掩码及格/单元索引；不读取答案选步，不为排名降低证明标准。
2. 需要独立技巧族时增加稳定键与代表分，子型复用 `kind`；调度器独立校验结果后才取得应用后的快照。复杂证据通过 `Deduction.proof`，现有协议足够则不扩 JNI。
3. 同步 `Labels.kt`、`Reasoning.kt`、高亮及四种语言下的技巧和证据资源；核对排序持久化、候选触点、读屏、长翻译。验证不同名称/规则是否真正需要分键。
4. 单测覆盖独立正例、反例、转置/换数、必要前提、候选安全、稳定选步和连续回放。保留 [公开首步历史样本](fixtures/first-findings.json) 等；即使参考有错也以单独新例标注有意偏离，不能重写历史预期去掩盖分歧。检查最新 [逻辑回放](逻辑基准.md) 与同候选状态上的差异。

源码、报告和旧版的历史数据都只代表对应版本及口径；[项目方向](总需求和下一步的计划.md) 是长期边界，不是待办排程。
