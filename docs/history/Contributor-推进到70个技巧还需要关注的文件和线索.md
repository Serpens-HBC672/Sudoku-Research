# Contributor：推进到 70 个数独技巧还需要关注的文件和线索

> **历史归档（非当前开发指令）。** 以下统计、源码行号、待办及验收建议仅适用于当时的分支与提交；该批迁移已经合并。后续 Rust 与 Android 均扩展到 76 项逻辑，另有显式揭晓。当前实践见 [NATIVE.md](../../NATIVE.md#rust-技巧目录) 与[逻辑基准](../../逻辑基准.md)。


审计基线：`Codex-Kotlin/Native/Kotlin/Collaborator/yzf-21-40`，提交 [`9a4df32d`](https://github.com/Serpens-HBC672/Sudoku-Research/commit/9a4df32d4738a592b6258397c9810ebc8b662dfd)。原网页基线为 [`1338524a448d` 的可读 JS](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/oracle/sudoku.html#L7632-L7689)，另核对同提交的 [AssemblyScript finder](https://github.com/Serpens-HBC672/Sudoku-Research/blob/1338524a448dc6d6a3b6d662061b262bb806572e/wasm-migration/assembly/basic-finders.ts)。离线参照为私有 YZF-70 的 `tests/techniques.json`、`src/keys.hpp`、`INDEX.md`、各条目说明和调度分支。只记录名字、定位和核对结果，不提交附件、其源码、私有题面或逐格结果。

## 结论：差六个目录项，不是差七套算法

| 口径 | 实际数量 | 落到哪里 |
|---|---:|---|
| Rust 普通逻辑注册表 | **63** | `native/core/src/techniques/mod.rs:23` 的 `REGISTRY`。前一批的 34 项 + 后一批的 29 项；不存在重复键。 |
| Rust 公共目录 | **64** | 同文件 `keys():345`、`advanced_order():623` 额外列 `bruteForce`。普通提示/列表传混合目录时 `scan():503–522` 跳过该键；仅单选时由 `search_reveal():567` 揭示唯一答案中的一格，不打分。 |
| 当前分支 Android/JNI 实际目录 | **14** | `android_catalog():631–637` 和 `evaluate_android():674` 只取前 14；`native/jni/src/lib.rs:74–86` 发给 `NativeEngine.catalog`。界面如果显示 63，不是这个分支 Android 默认目录这一口径；未知用户所用页面，本报告只确认源码。 |
| 原网页 `TECHNIQUE_CHAIN` | **53** | 同族可能拆成多个旧键，也有旧版独有键；它不是参考 ZIP 的 70 行。 |
| ZIP 目录 | **70** | **69 个逻辑目录项 + 1 个兜底**；第 70 项早已在 Rust 公共目录中。 |

逐行映射产生且仅产生六个未独立注册的编号：**#1 FullHouse、#14 Jellyfish、#15 AlmostPair、#16 AlmostTriple、#17 BUGOne、#18 AvoidableRectangle**。其中 #1 是既有结果的独立标签、扫描次序和证据差异；#14 是已有泛型、未挂四阶；#15/16 是一个共享判据的两档；#17/18 是现有近名 finder 不接受的局面。补齐六行，口径应报告 **69 个逻辑 + 1 个显式兜底 = 70 个目录项**。若目标改成 70 个普通逻辑项或 70 个 Android 可见项，要另定范围，不能靠本次对齐补出一个假缺项。

计数复现：从 `REGISTRY` 常量范围只取 `key`，查重；再从 ZIP 的 `tests/techniques.json` 的 `techniques[].kind` 按源顺序取得编号。下表明确写出每个异名和历史顺序差异（例如 ZIP #7 和 #8 并不是 Rust 的 7 和 8 的同名顺序）。计算旧 JS 数量时只取 `TECHNIQUE_CHAIN`，不数权重表、说明表或揭示分支。将“在某一盘列出的可用手法”与“全注册目录”分开：前者只返回当前有动作的键，不能拿来计目录。

## 当时尚缺的六项：文件、函数和判据

以下 JS 路径均相对于 `1338524a448d`；Rust 行号按审计基线。全表按 ZIP 编号，不据旧 JS 的选步来判 Rust 真假。

### #1 FullHouse（全满单元）

- **离线位置：** `notes/01_FullHouse.md:5–28` → `functions/F0362.dcmp:406`、`F0096.dcmp`；`readable/rebuilt.hpp::fullHouse`，以及有单独命中的 `tests/examples/FullHouse.json`。共同初盘的 `tests/reference.jsonl` #1 不命中，独立样例有命中，不矛盾。
- **现状：** 旧 JS `findNakedSingle`／`findHiddenSingle`（`sudoku.html:2156/2173`）无 `fullHouse` 键。Rust `native/core/src/techniques/singles.rs:3–21` 扫单候选格及单元中某数的唯一位置；在合法、正解候选仍在的状态，某行/列/宫只空一格，其缺失数必被当前 Singles 推出。只是输出仍叫 Single，扫描可能先选到别处，也不要求模式单元恰好一空格。
- **当时拟定的最小验收：** 按缺一格、缺一数建独立 finder，带单元证据；行、列、宫各一例；两个空格即不命中，即使某一格本来已是 Naked Single；两处可命中按约定稳定选步。不得靠给所有单候选换名字凑一个标签。

### #14 Jellyfish（普通四阶鱼）

- **离线位置：** `notes/14_Jellyfish.md:5–23` → `functions/F0362.dcmp:1647–1648` 调 `F0335(...,4,0)`，另见 `F0335.dcmp`／`F0095.dcmp` 与相应 `src/translated/*.inc`。这是四条行对四条列（或转置），普通纯行列鱼。
- **旧 JS 与 Rust：** `sudoku.html:2409` 的 `findFish(..., k)`、`TECHNIQUE_CHAIN:7648` 的 `jellyfish`；`assembly/basic-finders.ts:421` 的 `findFish`，第 1790 行挂 `findFish(4,15)`。Rust `native/core/src/techniques/fish.rs:5–45` 及 `combinations.rs:5–25` 已按 `N` 约束基线数、覆盖并集大小；`mod.rs:75–83` 只挂 2/3。带鳍四阶在 `advanced/geometry.rs::finned::<4>`，复杂四阶在 `advanced/fish_blossom.rs::complex_fish`，均不能替代普通键。
- **当时实测与拟定验收：** 从同一私有初盘重建 81 个扁平候选掩码，不给 JS 解；旧 JS 和 ZIP 皆命中，首步的 3 个删除集合相同。该对照只说明这一盘，不当正确性 oracle。宜从 `fish::find::<4>` 起步，做转置、刚好四条覆盖、第五条覆盖或无外部目标的反例，并检查旧两阶/三阶排序不变。

### #15 AlmostPair / #16 AlmostTriple（共享一套交叉区搜索）

- **离线位置：** `notes/15_AlmostPair.md:5–23`、`notes/16_AlmostTriple.md:5–23` → `functions/F0362.dcmp:1652–1660`，分别传 `2`、`3` 给 `F0912`；主要搜索落在 `functions/F0576.dcmp`，该文件约第 192、234、275、317 行调用 `F0452`。从这三个函数与 `src/translated/F0912.inc`、`F0576.inc`、`F0452.inc` 追两侧候选条件与动作的落位，而不是抄反编译正文。
- **为什么不算已迁移：** ZIP 的同名实例都含行/列与宫的交集证据及其两侧的 AHS、ALS，编号区分两数/三数。在旧 JS 的注册链和 AssemblyScript 搜索中无对应独立键；可研究 `sudoku.html:3469/3580/6962` 的 `findAlsXZ`、`findAhsXZ`、`findSueDeCoq`，但这些不是原样替代。Rust `advanced/links_als.rs:224/264/480/505` 的 `als_sets`、`als_xz`、`ahs_sets`、`ahs_xz` 为通用近集；`advanced/intersections.rs:7–58` 的 `sue` 要求交集及外围数字容量被锁满，不能代表 ZIP 两档全部分法。显/隐数组只在一个单元做子集，不满足交界证明。
- **当时实测与拟定验收：** ZIP 共同初盘两项各有 1 个删除；旧 JS 同盘独立的三个近似 finder 也可分别命中，不能据此说 Almost Pair/Triple 已覆盖。先还原共享扫描器的交集形状、AHS/ALS 两侧的必要条件、各类可删位置；用独立构造的两档各一套正例、转置、掉一侧限制的反例。公开复现不使用附件样本。不要为每档写一套重复算法，也不要把普通数组或 Sue de Coq 改名。

### #17 BUGOne（BUG+1）

- **离线位置：** `notes/17_BUGOne.md:5–28` → `functions/F0362.dcmp:1663` 起的内联分支（到下一入口附近），以及 `readable/rebuilt.hpp::bugOne`。除唯一一个三候选格外，其他空格均双值；试去三值格中的一位后，剩余双值骨架须总盘所有 27 单元逐数都为 0 或 2 次。唯一解前提下，该额外候选必真。
- **旧 JS 对照与 Rust 缺口：** `sudoku.html:6634`／`assembly/basic-finders.ts:995` 的 `findBugPlusOne` 聚焦三值格的行、列、宫计数，有单处为奇数就返回，不能替代 ZIP 的 27 单元校验。Rust `advanced/uniqueness.rs:271–295` 的 `bug` 明写 `extra < 2` 拒绝 BUG+1；应复用同文件 `Counts/choose_pairs` 里的双值骨架校验，保留现有 `bugPlusN` 入口不变。两套工具在离线共同初盘均未命中，不能当成 #17 的负覆盖结论。
- **当时拟定的最小验收：** 完整合法正例，证明只可填唯一额外候选；再构造三值格附近看似通过旧奇偶检查但别处单元不满足 0/2 的反例，以及 0 或多于 1 个额外候选的反例。没有纯粹 BUG+1 证明则留给其他逻辑，不读取已知答案制造填数。

### #18 AvoidableRectangle（可避免矩形）

- **离线位置：** `notes/18_AvoidableRectangle.md:5–26` → `functions/F0362.dcmp:1840` 起的内联分支，及 `src/translated/F0362.inc` 同标签。包中记录是“已定位未命中”，只凭注释不能认定所有变体；先核对分支对原始给定、已填数、候选位置分别读哪些字段。
- **旧 JS 与 Rust：** 旧链只有 `uniqueRectangleType1`、`uniqueRectangleType2`、`hiddenUniqueRectangle`（`sudoku.html:2752/2793/2850`），不是独立可避免矩形。Rust `advanced/uniqueness.rs:48–87` 的 `rectangle` 要四角都存在候选，两值掩码在四角参与；`board.rs:122–133` 对已填格返回 0 掩码，因此不会覆盖带后来填入角的可避免矩形。Rust 已有 `Board.givens()`、`Board.grid()`（`board.rs:157–161`），不需要扩 JNI 才能在 Rust 区分两者。
- **当时拟定的最小验收：** 枚举跨恰好两个宫的形状，验证若补某候选，交换两个数确会保留行、列、宫且不动 `givens`；后来填上的数字不能误当题面条件。正例附完整可满足见证；成对反例用同一当前盘和候选，但把一个被交换角从后填改为真正给定，应立即拒绝。再测跨四宫、数字不能成矩形、没可删候选。先落实能证明的基本型，其他分型写明未核。

## 当时拟定的实施顺序与边界（已归档）

1. **先做 #1 / #14**：独立小 finder 和泛型接线，首批就能测出排序与标签差异。以旧 Rust 63 键相对顺序及旧夹具不回退为前提；若打算改成逐项严格跟 ZIP 排名（例如 Naked / Hidden Single 的次序），单列兼容测试并明确授权，不静默重排用户自定义顺序。
2. **再做 #17 / #18**：两项都是独立唯一性判据，优先沿用真实双值骨架、原始题面验证及公开正反例。
3. **最后同批完成 #15 / #16**：同一共享证明防止相邻键打架；两档有不同的正例和边界，不能以“同一个 finder 有命中”当两档都通过。
4. **验收与计数**：分别报告逻辑表、公用目录、当前盘命中、Android 可见项；兼顾正反例、公开题库、稳定排序和连续应用。禁止错填、删正解、单步合并后空候选；原 JS 可比较，不是判错自证。若希望设置界面最终展示新目录，后续须另看 `NativeEngine.kt::catalog`、`GameViewModel.kt::catalogs`、`Labels.kt`、`Reasoning.kt` 与 JNI/评估兼容契约，不能为追数字直接放宽 `ANDROID_COUNT`。这份审计不迁移技巧、不改注册、不改 Android、CI 或发布。
5. **不混算工作范围**：旧 JS 的普通五阶 `squirmbagFish`、`pom`、`medusa3D` 等没有独立 ZIP 编号；近名 `complexSquirmbagFish` 也不是普通五阶。唯一矩形分型合并、AIC 中普通/分组拆分、DFC 同族多入口、异名 Exocet 都按表对账，不能用这些拆合凑出第七项。

## 逐条对账：ZIP 70 项 → Rust 实际注册位置

Rust 序号指普通 `REGISTRY` 的 1 基位置，不是 ZIP 编号；出厂扫描按现有 Rust 顺序。旧 JS 栏的键表示可定位的旧入口或明确注明的同族对照，不是行为等价声明。

| ZIP # | ZIP 名称 | Rust 实际序号 · 键 / 函数 | 原版 JS 可定位的关联 |
|---:|---|---|---|
| 1 | `FullHouse` | 无独立项；已由 `singles::naked/hidden` 覆盖填数结果 | 单格动作由 nakedSingle / hiddenSingle 覆盖；无专属键 |
| 2 | `HiddenSingle` | 2 · `hiddenSingle` → `singles::hidden` | `hiddenSingle` |
| 3 | `NakedSingle` | 1 · `nakedSingle` → `singles::naked` | `nakedSingle` |
| 4 | `LockedCandidates` | 3 · `lockedCandidate` → `locked::find` | `lockedCandidate` |
| 5 | `GSP` | 4 · `gsp` → `gsp::find` | `gsp` |
| 6 | `NakedPair` | 5 · `nakedPair` → `subsets::naked::<2>` | `nakedPair` |
| 7 | `NakedTriple` | 7 · `nakedTriple` → `subsets::naked::<3>` | `nakedTriple` |
| 8 | `HiddenPair` | 6 · `hiddenPair` → `subsets::hidden::<2>` | `hiddenPair` |
| 9 | `HiddenTriple` | 8 · `hiddenTriple` → `subsets::hidden::<3>` | `hiddenTriple` |
| 10 | `NakedQuad` | 9 · `nakedQuad` → `subsets::naked::<4>` | `nakedQuad` |
| 11 | `HiddenQuad` | 10 · `hiddenQuad` → `subsets::hidden::<4>` | `hiddenQuad` |
| 12 | `XWing` | 11 · `xWing` → `fish::find::<2>` | `xWing` |
| 13 | `Swordfish` | 12 · `swordfish` → `fish::find::<3>` | `swordfish` |
| 14 | `Jellyfish` | 未注册；`fish::find::<4>` 为现有泛型的候选复用方向 | jellyfish（真正的普通四阶） |
| 15 | `AlmostPair` | 无独立项；未发现该完整判据 | 无；sueDeCoq / ALS、AHS 仅供比较 |
| 16 | `AlmostTriple` | 无独立项；未发现该完整判据 | 无；sueDeCoq / ALS、AHS 仅供比较 |
| 17 | `BUGOne` | 无独立项；未发现该完整判据 | bugPlusOne（前提实现不同，见上） |
| 18 | `AvoidableRectangle` | 无独立项；未发现该完整判据 | 无；Unique Rectangle 分型不等价 |
| 19 | `Skyscraper` | 13 · `skyscraper` → `links::skyscraper` | `skyscraper` |
| 20 | `TwoStringKite` | 14 · `twoStringKite` → `links::kite` | `twoStringKite` |
| 21 | `EmptyRectangle` | 15 · `emptyRectangle` → `advanced::empty` | `emptyRectangle` |
| 22 | `ERIPair` | 16 · `eriPair` → `advanced::eri` | 无独立对照键 |
| 23 | `WWing` | 17 · `wWing` → `advanced::w_wing` | `wWing` |
| 24 | `XYWing` | 18 · `xyWing` → `advanced::xy` | 无独立键；xyChain 有三格同族情形 |
| 25 | `XYZWing` | 19 · `xyzWing` → `advanced::xyz` | `xyzWing` |
| 26 | `XYZRing` | 20 · `xyzRing` → `advanced::xyz_ring` | 无独立对照键 |
| 27 | `BUGPlusN` | 21 · `bugPlusN` → `advanced::bug` | 无；bugPlusOne 不是 N |
| 28 | `BivalueOddagon` | 22 · `bivalueOddagon` → `advanced::oddagon` | 无独立对照键 |
| 29 | `WXYZWing` | 23 · `wxyzWing` → `advanced::wxyz` | `wxyzWing` |
| 30 | `UniqueRectangle` | 24 · `uniqueRectangle` → `advanced::rectangle` | uniqueRectangleType1 / uniqueRectangleType2 / hiddenUniqueRectangle（Rust 合并并扩型） |
| 31 | `UniqueLoop` | 25 · `uniqueLoop` → `advanced::unique_loop` | 无独立对照键 |
| 32 | `ExtendedRectangle` | 26 · `extendedRectangle` → `advanced::extended` | 无独立对照键 |
| 33 | `FinnedXWing` | 27 · `finnedXWing` → `advanced::finned::<2>` | `finnedXWing` |
| 34 | `FinnedSwordfish` | 28 · `finnedSwordfish` → `advanced::finned::<3>` | `finnedSwordfish` |
| 35 | `FinnedJellyfish` | 29 · `finnedJellyfish` → `advanced::finned::<4>` | `finnedJellyfish` |
| 36 | `SueDeCoq` | 30 · `sueDeCoq` → `advanced::sue` | `sueDeCoq` |
| 37 | `Fireworks` | 31 · `fireworks` → `advanced::fireworks` | fireworkTriple / fireworkQuadruple / fireworkWWing / fireworkAlp（不保证全子型） |
| 38 | `BrokenWing` | 32 · `brokenWing` → `advanced::broken` | 无独立对照键 |
| 39 | `XChain` | 33 · `xChain` → `advanced::x_chain` | 无独立键；aic 同族 |
| 40 | `XYChain` | 34 · `xyChain` → `advanced::xy_chain` | `xyChain` |
| 41 | `AIC` | 35 · `aic` → `advanced::links_als::find::<41>` | `aic` |
| 42 | `GroupedAIC` | 36 · `groupedAic` → `advanced::links_als::find::<42>` | aic 内含分组；不是第二独立键 |
| 43 | `ALSXZ` | 37 · `alsXZ` → `advanced::links_als::find::<43>` | `alsXZ` |
| 44 | `ALSXYWing` | 38 · `alsXYWing` → `advanced::links_als::find::<44>` | 无独立对照键 |
| 45 | `ALSWWing` | 39 · `alsWWing` → `advanced::links_als::find::<45>` | 无独立对照键 |
| 46 | `AHSXZ` | 40 · `ahsXZ` → `advanced::links_als::find::<46>` | `ahsXZ` |
| 47 | `AHSXYWing` | 41 · `ahsXYWing` → `advanced::links_als::find::<47>` | 无独立对照键 |
| 48 | `AHSWWing` | 42 · `ahsWWing` → `advanced::links_als::find::<48>` | 无独立对照键 |
| 49 | `ALSChain` | 43 · `alsChain` → `advanced::links_als::find::<49>` | `alsChain` |
| 50 | `AHSChain` | 44 · `ahsChain` → `advanced::links_als::find::<50>` | 无独立对照键 |
| 51 | `DeathBlossom` | 45 · `deathBlossom` → `advanced::fish_blossom::find::<51>` | `deathBlossom` |
| 52 | `ComplexSwordfish` | 46 · `complexSwordfish` → `advanced::fish_blossom::find::<52>` | 无独立对照键 |
| 53 | `ComplexJellyfish` | 47 · `complexJellyfish` → `advanced::fish_blossom::find::<53>` | 无独立对照键 |
| 54 | `ComplexSquirmbagFish` | 48 · `complexSquirmbagFish` → `advanced::fish_blossom::find::<54>` | 无独立对照键 |
| 55 | `BlossomLoop` | 49 · `blossomLoop` → `advanced::fish_blossom::find::<55>` | 无；niceLoop 判据不同 |
| 56 | `ComplexAIC` | 50 · `complexAic` → `advanced::fish_blossom::find::<56>` | aic / niceLoop 属同族；非专属键 |
| 57 | `CellRegionFC` | 51 · `cellRegionFC` → `advanced::forcing::find::<57>` | multipleChain 同族；非严格对应 |
| 58 | `Whip` | 52 · `whip` → `advanced::forcing::find::<58>` | 无独立对照键 |
| 59 | `GWhip` | 53 · `gWhip` → `advanced::forcing::find::<59>` | 无独立对照键 |
| 60 | `DynamicChain` | 54 · `dynamicChain` → `advanced::forcing::find::<60>` | dynamicNishioChain / dynamicUnaryChain / dynamicMultipleChain 同族；非三个额外 ZIP 编号 |
| 61 | `Braid` | 55 · `braid` → `advanced::forcing::find::<61>` | 无独立对照键 |
| 62 | `GBraid` | 56 · `gBraid` → `advanced::forcing::find::<62>` | 无独立对照键 |
| 63 | `SKLoop` | 57 · `skLoop` → `advanced::large_patterns::find::<63>` | `skLoop` |
| 64 | `MSLS` | 58 · `msls` → `advanced::large_patterns::find::<64>` | `msls` |
| 65 | `Multifish` | 59 · `multifish` → `advanced::large_patterns::find::<65>` | 无独立对照键 |
| 66 | `JE` | 60 · `juniorExocet` → `advanced::large_patterns::find::<66>` | `juniorExocet` |
| 67 | `SeniorExocet` | 61 · `seniorExocet` → `advanced::large_patterns::find::<67>` | `seniorExocet` |
| 68 | `WeakExocet` | 62 · `weakExocet` → `advanced::large_patterns::find::<68>` | 无独立对照键 |
| 69 | `TripletOddagon` | 63 · `tripletOddagon` → `advanced::large_patterns::find::<69>` | tridagon（同族，仅按具体证据对照） |
| 70 | `BruteForce` | 兜底 · `bruteForce` → `search_reveal`；`keys()` 的第 64 项，不在普通表 | getHint 的 advanced 揭示，不在旧技术链 |
