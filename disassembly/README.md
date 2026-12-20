# Sudoku C++ WASM 函数级拆解包

二进制同分支提交 8976c8b45eb62a6979ee0458f2766583c17af5b4，SHA-256 d4487820c51bb72f85d82ee08e0d7afcc1eba43da4ea3fd3c4b6aec2f2b2dba0。Rust 只读基线 f0a79d43da58073ff059c4bb60c45f0ddea7102d。原件不替换，不迁移代码，不合并。

**三个缺失条目均已在中途候选快照上命中。** 三数字 Borescoper 命中 Type 1/4；四数字命中 Type 2；Qiu 命中 Dual。3 份快照共 5 条步骤、7 次删数（含不同证明里重复的动作）。独立 MRV 将每一个待删数字强制加回原题，均无解；没有使用私有 ZIP 或把 WASM 当 oracle。

| 入口 | 产物 |
| --- | --- |
| 二进制结构与 ABI | [ABI](ABI.md) · [31 个方法与偏移](evidence/engine-methods.tsv) · [间接槽](evidence/table-elements.tsv) |
| 函数导航 | [2,133 个函数](evidence/functions.tsv) · [直接调用边及调用点数量](evidence/direct-edges.tsv) · [字符串交叉引用](evidence/string-xrefs.tsv) |
| 全目录 | [73 个 WASM 键及对应 Rust finder](evidence/technique-crosswalk.tsv) |
| 缺失条目 | [三数字 Borescoper](techniques/01-borescoper-3.md) · [四数字 Borescoper](techniques/02-borescoper-4.md) · [Qiu](techniques/03-qiu.md) |
| 已有技巧 | [Junior Exocet](techniques/04-junior-exocet.md) · [链和秩](techniques/05-chains-rank.md) · [其他静态线索](techniques/06-static-leads.md) |
| 复验证据 | [实际调用点](evidence/selected-sites.tsv) · [缺失技巧回执](evidence/positives/) · [同名技巧回执](evidence/common/) |

## 复跑

需要 Node、Python 3、WABT。本轮 Node 24.24.0、WABT 1.0.39。仓库根目录运行：

    bash disassembly/tools/rebuild.sh sudoku_wasm.wasm /tmp/sudoku-wasm-evidence
    python3 disassembly/tools/check_witnesses.py

首条在临时输出目录生成完整 WAT、带原件文件偏移的反汇编（约 125 MB）、49,581 个直接调点、重点函数的连续片段及原件/插桩两份 JSON。10 组输入（3 份中盘、7 份公开初盘）完整返回校验全通过。WABT 的 C 风格 decompile 在这个原件上报内存越界；不交付伪称原 C++ 的伪代码。仓内保留紧凑索引、重点摘录和可重建脚本。

## 证据分级

- **执行并定位调用点**：插桩实际执行该条 call，原件与临时插桩版返回完整 JSON 一致。
- **执行到函数**：入口记录或位置/字符串对应，但没有锁定具体被调用的那一条边或内部职责。执行过不等于它产生最终选步。
- **静态或目录**：只证明有文字、指令引用或注册项，不证明该变体能出步。匿名函数用 f+数字，不伪造 C++ 名字。全目录表对尚未深挖的键明确标为 directory only。
