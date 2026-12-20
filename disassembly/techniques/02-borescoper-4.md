# 四数字 Borescoper

本例是公开题 #2 的第 56 步之后，[精确快照](../fixtures/borescoper4-type2.json)。deadly_patterns_json(4,2,20) 返回 Type 2；mask 31 也恰好一条；mask 1 和 0 没有该条。

仍经成员 f2113，实际走 **0x37a187 → f811**，不走三数字例的 0x37a13d。f811 在 0x12bf6f 进入 f1134；f1134 的两个 f1132 调用点都触发，f1131 在 0x23bcdb 触发。四数字键引用见 f1131 0x2330ad、f1132 0x235dc7。0x37a20f → f285 一次，0x37a6d3 → f245 一次。它们共享框架，不应为了凑独立技巧数量把同一个 dispatcher 假说成两套 C++。

基础数 {1,3,4,8}。结构格 r4c6、r5c6、r1c1、r1c3、r4c1、r4c3、r5c1、r5c3。两处守卫的额外数 2 分布在 r4c6 与 r1c1。若两处 2 都不成立，局部可交换并保持行列宫数字集合，违反原题唯一性；因此 r1c6 看到两处，删 2。独立强制 r1c6=2 后无解。移植先做“两个守卫同数且公共可见”这一个子型，不套给所有四数字模式。

[回执](../evidence/positives/borescoper4-type2.json) · [分型扫描](../evidence/borescoper4-type2-mask-scan.json)
