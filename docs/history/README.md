# 历史迁移记录（非当前待办）

早期项目从 HTML/JavaScript 与 AssemblyScript/WASM 迁移至 Kotlin + Rust 时，曾以 YZF 的 70 个目录项为阶段目标，并按批次审计参考实现。以下文档保留当时的证明要求、数量口径、首步差分、正反例及实测结果；文件中“待办”“下一步”“当前分支”等均只指该历史阶段，不是今日的开发指令。源代码行号应在对应固定提交上阅读。

| 档案 | 当时的范围 / 保留价值 |
| --- | --- |
| [Collaborator-YZF-21-40](Collaborator-YZF-21-40.md) | 原 14 项之后的 20 个 Rust finder，旧 JS 与离线参照判据差异 |
| [Contributor：41–70 项迁移差异](Contributor-第41至70项数独技巧迁移差异.md) | 29 个高阶逻辑及独立揭晓，附当时验收数据、枚举边界与参考证据 |
| [Contributor：推进到 70 项的目录审计](Contributor-推进到70个技巧还需要关注的文件和线索.md) | 查明原 63 项逻辑到 69 项逻辑的六个缺口，以及 YZF 编号、旧 JS 键、Rust 注册位置之间的映射 |

这些步骤已不再是主分支的迁移任务：69 个 YZF 逻辑键已接入 Android；随后 Studio 来源的七个技巧族并入 Rust 与 Android，成为 76 项逻辑与独立 Brute Force。详见[当前原生开发文档](../../NATIVE.md#rust-技巧目录)及[当前公开基准](../../逻辑基准.md#当前结果)。

- [旧版根目录开发计划（整理前固定快照）](https://github.com/Serpens-HBC672/Sudoku-Research/blob/5f0e49ca089087098d081552cf9075787c693851/总需求和下一步的计划.md) 供追溯历史顺序；[现行项目方向](../../总需求和下一步的计划.md)只保留长期原则。
- [原始 Web 归档](https://github.com/Serpens-HBC672/Sudoku-Research/tree/legacy/web-final) 保留实现及前端迁移历史。
- 三份原位置的完整原文仍在 [本轮整理前的 Git 快照](https://github.com/Serpens-HBC672/Sudoku-Research/tree/5f0e49ca089087098d081552cf9075787c693851)；此目录仅修订归档说明、相对链接与历史任务小标题，未把旧测量改成新结果。
