# Qiu：Dual QDP 正例

公开题 #3 的第 56 个 Rust 逻辑步后。[候选快照](../fixtures/qiu-dual.json)经 qiu_deadly_patterns_json(128,20) 得 Dual QDP (Distinguishing UR)，删 r2c4 的 7。掩码 255 同结果，0、1、2、4、8、16、32、64 在该快照都不出该步。这不代表完整类型枚举。

F[24] → f1597 包装，成员槽 23→f2110（0x37912d）。0x379338 → f1127、0x379442 → f288，之后实测 **0x37947f → f808**（0x122c25，36,871 字节）。f808 内 0x122c56 → f1127、0x122ff9 → f398（四次）。0x379500 → f285、0x379966 → f245 各一次。f808 内另有 Type 3 Hidden Set 和 Type 4 字符串，只是静态线索，不是本例走法。

此分型实际比较行、列方向能否区分同一矩形的两种状态，只有一侧成立。回执中若 r2c4=7 成立，会补齐失败的列向判据，产生矛盾；独立强制 7 后无解。精确结构/格组见[回执](../evidence/positives/qiu-dual.json)。移植建议先做 Dual 正例加两个方向都通过/都不通过的反例，再分开做 Hidden Set、Transfer Core 与 External，不把全部 Qiu 归成唯一矩形。
