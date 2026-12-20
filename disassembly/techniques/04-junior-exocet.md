# Junior Exocet：同一技巧的删数差异

Rust 对照为 advanced/junior.rs 的 Frame、alternatives、Support::finding 和 find。它已具备普通、联动及双重框架，不要重新注册一个相同入口。

二进制两例均经 0x268cab → f1212；下游实际 **f1407 在 0x2d8559 → f1047**（0x1ac1c2）。f1047 的 X-Rule 文字引用在 0x1aca2c/0x1ae63c、Mirror Check 在 0x1ad175/0x1aeae5。f1039 也有类似引用，但两例未执行该函数，不能只凭文字替换函数归因。

| 快照 | 底格、目标组 | 同删 | WASM 此步独有 |
| --- | --- | --- | --- |
| [#22](../evidence/common/22.json) | 摆底 r1c7/r2c7，两侧 r4c8/r4c9、r7c8/r7c9 | r7c9≠3 | X-Rule：r1c7≠7 |
| [#41](../evidence/common/41.json) | 底格 r3c1/r3c2，两侧 r1c4/r2c4、r1c7/r2c7 | r2c4≠2 | X-Rule r3c2≠9；Mirror r1c8≠5、r2c4≠7/9、r2c5≠2、r2c6≠2 |

先固化上述 7 个额外动作和各自前提（均经独立零解检验），不把动作硬编码进 Rust。默认 JEPOM 关闭，这两次差异不能归为 JEPOM。Senior / Weak 等分型需各自证据，不能靠同名扩大。
