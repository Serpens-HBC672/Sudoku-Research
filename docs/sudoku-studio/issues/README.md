# Sudoku Studio 上游 Issue 草稿

这四份报告涵盖六项反馈，依据 [kyoyama-kazusa/Sudoku 的 af01a1a7](https://github.com/kyoyama-kazusa/Sudoku/tree/af01a1a7c35649b0e4a439d3be735c113ea20fd4) 整理。尚未直接运行上游 C#。Broken Loop 的性能数据来自 Rust 移植版，Fat Ring 的数字为理论枚举上界。

发布前请在[上游 Issues](https://github.com/kyoyama-kazusa/Sudoku/issues) 核对是否已有相同报告。每个文件对应一条 Issue，首行去掉 `# ` 后用作标题，其余内容用作正文。请保留验证范围及待核实事项。

- [Trivalue Oddagon XZ 按数字顺序配对守护格，交换 5 和 6 后可能误删解值](trivalue-oddagon-xz.md)
- [Broken Loop 行列遍历键冲突及修正后的搜索开销核验建议](broken-loop.md)
- [FatRingStepSearcher 可提前固定交点，减少无效行列子集枚举](fat-ring.md)
- [Qiu Case 1 Type 2 的额外数字掩码能否覆盖双角格共享额外数字？](qiu-case-1-type-2.md)

Unique Matrix Type 3 和 Type 4 已有 [#818](https://github.com/kyoyama-kazusa/Sudoku/issues/818) 和 [#819](https://github.com/kyoyama-kazusa/Sudoku/issues/819)，无需重复提交。
