# 分组链、SK Loop、GSP

**g-Whip**：f356（0x0474f0）在 #25、#38、#39 的入口分别执行 2/2/1 次，0x0476e6 引用 g-Whip，0x0497bc 引用 ProofShape:SingleSpine。WASM 的三个动作分别删 r6c1 的 6、r8c7 的 9、r1c1 的 5；回执链长 11/11/16、组节点数 2/2/7，终点是宫 3、宫 4、列 5。Rust 默认首步在 groupedDynamicChain 子型：前两题删数不同，#39 同删。Rust 已有 gWhip，应该比较推理图和选步优先级，不是当成缺项。见 [#25](../evidence/common/25.json) / [#38](../evidence/common/38.json) / [#39](../evidence/common/39.json)。

**SK Loop**：#21 两端首步都删同样 13 个数。实际 f1407 经 0x2d8226 → f1057（0x1c7152），原件 0x1c9b9f 引用 Domino/SK Loop 标签。回执标明 16 格、8 个几何段、16 个数字/单元名额、秩零。Rust large_patterns.rs 中 sk/locked_cells 是对照。#22/#41 也进入 f1057，却最终返回 JE；命中函数不能代替回执归属。[#21 完整出步](../evidence/common/21.json)。

**GSP**：#47 两端首步 18 个删除完全相同。对接 Rust gsp::find 时须区分原始 givens 与填数形成的新对称。此包确认公共选步调用路径及动作，没有把专用内层函数硬指给某个编号。[#47 回执](../evidence/common/47.json)。
