# 原生 Tdoku：同题、同核、同限额的 Rust 性能验收

三组分别判定；门槛是优化 Rust 墙钟中位数不超过同组原版 C++ 的 1.15 倍。完整原始观测见 [逐轮 CSV](native-triplet.csv)，不以跨题组平均值代替分组结论。

| 题集 | 原版 C++（ms） | 主线 Rust（ms） | 优化 Rust（ms） | 优化 Rust 对 C++ | 对主线 Rust 加速 |
|---|---:|---:|---:|---:|---:|
| 57 道项目基准 | 1.927 | 11.598 | 1.953 | +1.3% | 5.94× |
| 943 道论坛难题 | 59.809 | 338.474 | 62.724 | +4.9% | 5.40× |
| 1000 道整批计时 | 60.958 | 359.558 | 61.398 | +0.7% | 5.86× |

## 测量边界

- 主线对照：`50e7878ea7840a9b7866bdadccdf169156fa0c33`；优化实现：`ae9fdd09594d5fcd2f1037019f6c9357da15c512`。两端 Rust 都调用正式 `sudoku_core::BruteForceSolver::Tdoku.check`，并返回 `Unique(Grid)`；没有只测试私有热函数。
- C++：未修改的 [上游 af426180 的 solver_dpll_triad_simd.cc](https://github.com/t-dillon/tdoku/blob/af426180dc53aef89b82868e7b3fdfcf42165654/src/solver_dpll_triad_simd.cc)，调用 `TdokuSolverDpllTriadSimd(grid, 2, 0, …)`。仓内 [Tdoku 资产](../../assets/tdoku/README.md) 为基准数据集。两端同样求唯一区分或第二解即停。C++ 计数接口不返回唯一解棋盘；Rust 即使按公开接口构造棋盘也计入耗时。传播顺序或搜索树不要求完全相同，没有只求第一解、缓存题面答案、按语料预分类或并行解题。
- 复用 [原题文件](puzzles-1000.txt)，SHA-256 `16204b8e42747b6a0e79556722e8e6440c06bc6367466b338514a6aade09ab2e`。57 道项目基准 + 来自原版论坛难题集的 943 道。整批 1000 道独立计时，不是把前两行相加。
- 单台 x86-64 Linux 云机，Intel Xeon Platinum 8573C，单线程绑定逻辑 CPU 5（开始前 3 秒采样空闲 94.7%）。客体报告约 2.30 GHz，未锁定物理机频率；云调度会影响个别轮次。GCC 14.2.0 `-O3 -march=native`；Rust 1.88.0 (LLVM 20.1.5) Cargo release，`-C target-cpu=native`、关闭 LTO。两端均可使用同一主机的全部原生指令集；没有单方面禁用 C++ 的 AVX-512。题面预读/格式转换、进程启动、输出均不在计时区。每种程序每组先跑 2 遍暖机；每轮每种程序连续完整处理 20 批，12 轮，程序顺序按正反顺序并轮换首位，报告每批毫秒数与各程序中位数。
- 12 轮的单轮 Rust/C++ 比值范围：project57 0.80–2.01×，forum943 0.73–1.17×，combined1000 0.52–1.33×。报告中位数，不声称每一轮都在 15% 内。对受调度影响最大的短题组，额外连续 200 批/轮重测 12 轮：C++ 2.048 ms、主线 Rust 12.707 ms、优化 Rust 2.108 ms（+2.9%）；见[独立加长复测 CSV](project57-long.csv)。复测只需在下方的计时命令增加 `--dataset project57 --repeats 200`。
- 这是该 x86-64 原生配置的结果。AMD/其他 CPU、无 AVX2 的旧机器、Android/ARM 或 WebAssembly 未在此实测；不把旧报告在另一台主机上的 SSE4.2 绝对值当成本次基线。

## 实现为什么变快

主线只把两处八通道按位运算向量化，宫内 9 格仍分散扫描，传播时在格、宫、横带和纵叠间反复重建掩码。[新后端](../../native/core/src/tdoku/packed.rs) 把一宫的 9 个候选集及 6 个“该数字不在此小行/列”的掩码放进同一 4×4 布局。行列轮换可让一宫所有约束同时更新。每条横带/纵叠为数字保留 6 种合法宫间排列，宫的变化先积累成位掩码，只在确有新排除时通知正交邻居。选择分支时先选未固定且排列最少的带，再选择具有较少可能排列的数字；第一分支假定其首个排列成立，第二分支排除该排列。搜索预算在尝试子分支之前扣除，包括立即矛盾的分支。

分派只在 x86-64 检测到 AVX2 和 POPCNT 时走新后端。其余 CPU、原公共 API、重复给定冲突、两份见证的差异位置以及达到预算时返回 `SearchLimit` 的契约均保留。没有改 UI、Kotlin、JNI、CI、Release 或逻辑技巧注册表。

## 正确性和可复现性

- [3 项正式 crate 集成测试](../../native/core/tests/tdoku_optimized.rs) 全过。每一道题均独立用 Dancing Links 确认唯一解，并验证每个原给定、81 个数字与 27 个单元，不用 C++ 给 Rust 判对错。还覆盖有重复给定、无重复给定但无解、空盘多解和恰有两个解时的逐格见证差集。
- 搜索预算 0、1 时必须返回错误而不能冒报无解；单独编译真实 Rust 1.88 求解器模块后，预算用例及上列 3 项共 4/4。
- 整个 crate 的 `cargo test --lib` **未通过**：主线对照及优化分支均在未修改的 `native/core/src/techniques/advanced/tests.rs:244` 报 E0425（`check` 未导入）。该既有问题不影响 release 公开接口、定向集成测试或计时程序；没有越界修其他技巧文件，也未将这些测试计作通过。

复现时先检出原版 C++ 指定提交；为基线 Rust 使用同一计时示例（只从本分支复制示例文件，不带求解器）。两份构建产物分别命名为 `rust-before`、`rust-after`；下列命令假定在项目根目录：

```sh
D=benchmarks/tdoku-rust-optimization
g++ -O3 -march=native -std=c++17 -I"$TDOKU/include" "$D/upstream_compare.cc" \
    "$TDOKU/src/solver_dpll_triad_simd.cc" "$TDOKU/src/util.cc" -o cpp-ref
# 分别在两棵 Rust 树构建；保存 native/target/release/examples/tdoku_compare。
CARGO_PROFILE_RELEASE_LTO=off RUSTFLAGS="-C target-cpu=native" \
    cargo +1.88.0 build --release --manifest-path native/Cargo.toml -p sudoku-core --example tdoku_compare
cargo +1.88.0 test --release --manifest-path native/Cargo.toml -p sudoku-core --test tdoku_optimized
python3 "$D/compare.py" "$D/puzzles-1000.txt" ./cpp-ref ./rust-before ./rust-after --cpu 5 --max-ratio 1.15 > measured.csv
```
