# Qiu Case 1 Type 2 的额外数字掩码能否覆盖双角格共享额外数字？

请教 [Case 1 的分型逻辑](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Uniqueness/QiuDeadlyPatternStepSearcher.cs#L238-L263)。若两角格候选为 A 和 B，当前额外数字为 (A∪B) − (A∩B)。[Type 2](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Uniqueness/QiuDeadlyPatternStepSearcher.cs#L413-L426) 要求该集合只有一个数字，所以它只能出现在一个角格中。此时 Type 1 的单格检查也会通过，OnlyFindOne 下会先返回 Type 1。收集全部步骤时 Type 1 会加入累积器并返回 null，因此仍可能进入 Type 2。

若两个角格均为 {1,2,3}，交叉线锁定的只有 {1,2}，则 3 是共同的非锁定数字。当前第 239 行就会挡住该形状。这里仅举掩码示例，尚未用 C# 验证完整盘面。

想确认 Type 2 的定义是否包含这类双角格共享额外数字的情况？若包含，建议针对 Type 2 单独从锁定数字推导额外数字，并对两种收集模式分别做回归。

这里讨论的是分型与覆盖范围。两种技巧解释同一消除可能符合设计，单凭重叠无法判定逻辑错误。
