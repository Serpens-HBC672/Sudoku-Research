# Broken Loop 行列遍历键冲突及修正后的搜索开销核验建议

核对 main（af01a1a7）的 [DFS 空间映射](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Invalidity/BrokenLoopStepSearcher.cs#L267-L294) 时发现，Row 和 Column 分支都调用了 `Space.RowDigit`。

沿第 3 行数字 5 走过一次后，`traversedSpaces` 里有 `Space.RowDigit(2, 4)`。随后尝试沿第 3 列数字 5 扩展时也会生成同一个键，在第 279 行被剪掉。[Space](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Core/Concepts/Supersymmetry/Space.cs#L274-L296) 和 [SpaceSet.Contains](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Core/Concepts/Supersymmetry/SpaceSet.cs#L104-L109) 本身可以区分这两个约束。

建议将第 272 行改为

```cs
_ => Space.ColumnDigit(nextCell.GetHouse(HouseType.Column) - 18, nextCandidate % 9)
```

可在映射测试里先登记行，再断言同下标、同数字的列仍未访问，反向也测一次。

这里确认的是键冲突。第 275 行已有关于剪枝可能漏解的说明，这一改动保留原有的回溯策略。尚未在 C# 运行时量化具体漏掉的步骤或修正后的耗时。

### 建议同时核验未命中时的耗时

区分行列后，原先被冲突挡住的分支可能参与搜索。建议在 C# 中用相同候选快照比较改动前后的 DFS 扩展次数、分配量、命中率和 P95，单独看最终未找到步骤的调用。可从[每次递归建立的 availableNext 列表](https://github.com/kyoyama-kazusa/Sudoku/blob/af01a1a7c35649b0e4a439d3be735c113ea20fd4/src/Sudoku.Analytics/Analytics/StepSearchers/Invalidity/BrokenLoopStepSearcher.cs#L136-L145)入手，确认分配是否值得优化。

作为选取测试场景的参考，独立的 Rust 移植版在 49,158 道 17 线索题的一轮带计时评估中，按技巧调度实际调用 Broken Loop 929 次，命中 30 次。累计约 8.10 秒，其中未命中约 7.94 秒。单次中位数 0.765 ms，P95 29.18 ms，最长约 1.26 秒。

Rust 版使用广度优先搜索，当前 C# 使用 DFS，两者的状态去重、分配和运行时也有差异。上述数字仅描述 Rust 端，不能据此判断 C# 有同等延迟，也不能将耗时归因于行列映射。
