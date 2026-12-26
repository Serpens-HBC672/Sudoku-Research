# FatRingStepSearcher 可提前固定交点，减少无效行列子集枚举

[Collect 第 70–99 行](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Wings/FatRingStepSearcher.cs#L70-L99) 先生成行列子集对，再要求交集为指定中心格。两个集合都来自空格，因此中心已填时可直接跳过。中心为空时可以固定选中它，只从两臂分别选取剩余格。

按现有第 91 行的过滤语义，行列所选格数 r、c 之和为 10 时也会跳过。保持这个行为，可以直接限制 r+c≤9。

用全空盘计算组合数上界，r 从 2 到 7，c 从 2 开始。

- 当前进入第 84 行的次数为 81 × Σ C(9,r) C(9,c)，r+c≤10，共 15,282,756 对。
- 固定交点后为 81 × Σ C(8,r−1) C(8,c−1)，r+c≤9，共 2,091,744 对。

这是循环次数上界，未测量 C# 实际耗时。建议对照优化前后的有效子集顺序、首个步骤和全部消除，特别覆盖中心已填和 r+c=10 的边界。第 75 行注释允许最多 9 个不同格，若希望纳入 9 格模式，可另外讨论第 91 行的边界。

### 抵消宫唯一性

另核对了 [Add(digit, block)](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Wings/FatRingStepSearcher.cs#L175-L201) 是否可能因同一数字匹配多个宫而重复插入。按现有条件推演，抵消宫应当唯一，尚未发现异常。

[SharedLine 检查](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Wings/FatRingStepSearcher.cs#L110-L122) 保证待抵消的数字在中心以外的横臂和纵臂上各至少出现一次，否则所有位置都在同一行或列。[备选宫](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Wings/FatRingStepSearcher.cs#L24-L38) 均与中心行、列不相交，所以空矩形只能用其列覆盖横臂候选、用其行覆盖纵臂候选。这一列和一行唯一确定了宫。若同一臂上出现多个不同位置，则没有可行的宫。

请帮忙核实这个推导是否覆盖所有分支。若成立，建议把唯一性作为测试断言，或直接从两臂的位置定位唯一可能的宫，再检查空矩形。这样也能减少遍历。当前没有重复键崩溃的复现。
